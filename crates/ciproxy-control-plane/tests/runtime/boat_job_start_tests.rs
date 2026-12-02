//! A public-pool Boat sandbox gets the job decision of the fork rule. The
//! sandbox token names the runner, and GitHub's saved job gives the facts.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use ciproxy_control_plane::boat_callback;
use ciproxy_control_plane::boat_job_start::{self, BoatJobStarts};
use ciproxy_github::assignments::AssignmentService;
use ciproxy_github::persistence::StoreAdapter;
use ciproxy_github::runtime::SystemRuntime;
use ciproxy_store_interface::github::{DemandPhase, GithubJob, Repository, RepositoryIdentity};
use ciproxy_store_interface::organizations::{PublicRepositories, RepositoryAccess};
use ciproxy_store_interface::scale_sets::{RunnerPool, ScaleSet};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

use super::overflow_support::Harness;
use super::settled::Settled;
use super::support::at;

const JOB_START_URL: &str = "https://app.ciproxy.example/hooks/boat/job-start";

/// Start one Boat sandbox for a job of a scale set of the given pool.
async fn sandbox(pool: RunnerPool) -> (Harness, GithubJob, Value) {
    let harness = Harness::new(false, false).await;
    let fixture = &harness.fixture;
    let label_id = fixture.intent.runner.label_id;
    let set = ScaleSet {
        id: Uuid::new_v4(),
        organization_id: fixture.organization,
        label_id,
        github_id: 54,
        runner_group_id: 55,
        pool,
    };
    let scale_set_id = if pool == RunnerPool::Public {
        // A public scale set drains while the public switch is off.
        fixture
            .store
            .save_repository_access(
                fixture.workspace,
                fixture.organization,
                &RepositoryAccess::AllPrivate,
                PublicRepositories {
                    allowed: true,
                    ..PublicRepositories::default()
                },
            )
            .unwrap();
        fixture
            .store
            .create_scale_set(fixture.workspace, &set)
            .unwrap();
        set.id
    } else {
        fixture.intent.runner.scale_set_id
    };
    fixture
        .store
        .replace_repositories(
            fixture.workspace,
            fixture.organization,
            &[Repository {
                id: 8,
                full_name: "org/repo".into(),
                private: false,
                default_branch: "main".into(),
            }],
        )
        .unwrap();
    let job = harness.queued_for(label_id, scale_set_id);
    harness.runtime.settled_tick().await.unwrap();
    let input = harness.ports.inputs.lock().unwrap().remove(0);
    (harness, job, input)
}

fn router(harness: &Harness) -> Router {
    let store = harness.fixture.store.clone();
    boat_job_start::router(Arc::new(BoatJobStarts {
        overflow: harness.service.clone(),
        store: store.clone(),
        assignments: Arc::new(AssignmentService {
            store: Arc::new(StoreAdapter::new(store, Arc::new(SystemRuntime))),
        }),
    }))
}

fn ask(token: &str, runner: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/hooks/boat/job-start")
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"runner_id": runner, "job_id": "worker-job-1"}).to_string(),
        ))
        .unwrap()
}

async fn answer(router: &Router, token: &str, runner: &str) -> Result<Value, StatusCode> {
    let response = router.clone().oneshot(ask(token, runner)).await.unwrap();
    if response.status() != StatusCode::OK {
        return Err(response.status());
    }
    let bytes = to_bytes(response.into_body(), 4096).await.unwrap();
    Ok(serde_json::from_slice(&bytes).unwrap())
}

fn credentials(input: &Value) -> (String, String) {
    (
        input["exit_report_token"].as_str().unwrap().to_owned(),
        input["configure"]["runner_id"].as_str().unwrap().to_owned(),
    )
}

/// GitHub reports the job started on the runner of the sandbox.
fn started(harness: &Harness, mut job: GithubJob, head: Option<i64>) {
    job.phase = DemandPhase::Started;
    job.started_at = Some(at());
    job.runner_github_id = Some(100);
    job.facts.head_repository = head.map(|id| RepositoryIdentity {
        id,
        full_name: "someone/repo".to_owned(),
    });
    harness
        .fixture
        .store
        .save_github_job(harness.fixture.workspace, &job, at())
        .unwrap();
}

#[tokio::test]
async fn private_pool_sandbox_gets_no_job_start_url_and_github_only() {
    let (harness, _, input) = sandbox(RunnerPool::Private).await;
    assert_eq!(input.get("job_start_url"), None);
    let (token, runner) = credentials(&input);
    assert_eq!(
        answer(&router(&harness), &token, &runner).await,
        Ok(json!({"type": "github_only"}))
    );
}

#[tokio::test]
async fn public_fork_job_waits_for_github_then_is_refused_and_the_exit_deletes_it() {
    let (harness, job, input) = sandbox(RunnerPool::Public).await;
    assert_eq!(input["job_start_url"], json!(JOB_START_URL));
    let (token, runner) = credentials(&input);
    let router = router(&harness);
    assert_eq!(
        answer(&router, &token, &runner).await,
        Ok(json!({"type": "pending"}))
    );
    started(&harness, job, Some(9));
    assert_eq!(
        answer(&router, &token, &runner).await,
        Ok(json!({"type": "refused", "reason": "fork"}))
    );

    // The Worker fails the job, the runner exits, and the exit report
    // deletes the sandbox. The token then answers nothing more.
    let exit = Request::builder()
        .method("POST")
        .uri("/hooks/boat/runner-exit")
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"type": "runner_exited", "runner_id": runner, "exit": {"code": 1}}).to_string(),
        ))
        .unwrap();
    let response = boat_callback::router(harness.service.clone())
        .oneshot(exit)
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(harness.ports.deletes.load(Ordering::SeqCst), 1);
    assert_eq!(
        answer(&router, &token, &runner).await,
        Err(StatusCode::UNAUTHORIZED)
    );
}

#[tokio::test]
async fn public_job_without_a_head_repository_is_refused() {
    let (harness, job, input) = sandbox(RunnerPool::Public).await;
    let (token, runner) = credentials(&input);
    started(&harness, job, None);
    assert_eq!(
        answer(&router(&harness), &token, &runner).await,
        Ok(json!({"type": "refused", "reason": "fork"}))
    );
}

#[tokio::test]
async fn trusted_public_job_runs_with_github_only() {
    let (harness, job, input) = sandbox(RunnerPool::Public).await;
    let (token, runner) = credentials(&input);
    started(&harness, job, Some(8));
    assert_eq!(
        answer(&router(&harness), &token, &runner).await,
        Ok(json!({"type": "github_only"}))
    );
}

#[tokio::test]
async fn wrong_token_or_runner_gets_401_with_no_detail() {
    let (harness, _, input) = sandbox(RunnerPool::Public).await;
    let (token, runner) = credentials(&input);
    let router = router(&harness);
    for (token, runner) in [
        ("not-a-sandbox-token", runner.as_str()),
        (token.as_str(), &Uuid::new_v4().to_string()),
    ] {
        let response = router.clone().oneshot(ask(token, runner)).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        let body = to_bytes(response.into_body(), 4096).await.unwrap();
        assert!(body.is_empty(), "a refusal of the token gives no detail");
    }
    let unsigned = Request::builder()
        .method("POST")
        .uri("/hooks/boat/job-start")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"runner_id": runner, "job_id": "worker-job-1"}).to_string(),
        ))
        .unwrap();
    assert_eq!(
        router.oneshot(unsigned).await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
}
