//! The job decision for a public-pool Boat sandbox, mounted outside browser
//! authentication.
//!
//! The sandbox asks with its exit-report token. The token names the runner,
//! and the job facts come from GitHub, never from the sandbox.

use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::routing::post;
use axum::{Json, Router};
use ciproxy_github::assignments::JobAssignments;
use ciproxy_github::persistence::session::ListenerTarget;
use ciproxy_github::scale_sets::JitRegistration;
use ciproxy_overflow::api::{Overflow, TokenRunner};
use ciproxy_overflow::error::Error;
use ciproxy_protocol::agent::JobPreparationOutcome;
use ciproxy_protocol::boat::{BoatJobDecision, BoatJobStart};
use ciproxy_protocol::identifiers::JobId;
use ciproxy_protocol::jobs::{JobIdBinding, RefusalReason};
use ciproxy_protocol::secret::Secret;
use ciproxy_store_interface::github::DemandPhase;
use ciproxy_store_interface::scale_sets::RunnerPool;
use ciproxy_store_interface::store::Store;
use uuid::Uuid;

/// The services that decide the job of a Boat runner.
pub struct BoatJobStarts {
    /// Authenticates the sandbox token and names its runner.
    pub overflow: Arc<dyn Overflow>,
    /// Saved Boat runners, scale sets, and GitHub jobs.
    pub store: Arc<dyn Store>,
    /// The same assignment decision as for an own-machine runner.
    pub assignments: Arc<dyn JobAssignments>,
}

/// Mount only the narrow token-authenticated job-start route.
pub fn router(starts: Arc<BoatJobStarts>) -> Router {
    Router::new()
        .route("/hooks/boat/job-start", post(job_start))
        .with_state(starts)
}

async fn job_start(
    State(starts): State<Arc<BoatJobStarts>>,
    headers: HeaderMap,
    Json(start): Json<BoatJobStart>,
) -> Result<Json<BoatJobDecision>, StatusCode> {
    let Some(token) = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .filter(|value| !value.is_empty())
    else {
        return Err(StatusCode::UNAUTHORIZED);
    };
    let Ok(runner) = start.runner_id.0.parse::<Uuid>() else {
        return Err(StatusCode::BAD_REQUEST);
    };
    let runner = match starts
        .overflow
        .token_runner(Secret::new(token), runner)
        .await
    {
        Ok(runner) => runner,
        Err(Error::InvalidToken) => return Err(StatusCode::UNAUTHORIZED),
        Err(_) => return Err(StatusCode::SERVICE_UNAVAILABLE),
    };
    match starts.decide(runner, start.job_id).await {
        Ok(decision) => Ok(Json(decision)),
        Err(()) => Err(StatusCode::SERVICE_UNAVAILABLE),
    }
}

impl BoatJobStarts {
    async fn decide(
        &self,
        runner: TokenRunner,
        worker_job_id: JobId,
    ) -> Result<BoatJobDecision, ()> {
        let store = self.store.clone();
        let read = tokio::task::spawn_blocking(move || {
            let workspace = runner.workspace_id;
            let organization = runner.organization_id;
            let intent = store
                .boat_runner_intents(workspace)?
                .into_iter()
                .find(|intent| {
                    intent.runner_id == runner.runner_id
                        && intent.organization_id == organization
                        && intent.scale_set_id == runner.scale_set_id
                });
            let set = store
                .scale_sets(workspace, organization)?
                .into_iter()
                .find(|set| set.id == runner.scale_set_id);
            let jobs = store.github_jobs(workspace, organization)?;
            Ok::<_, ciproxy_store_interface::error::Error>((intent, set, jobs))
        })
        .await;
        let Ok(Ok((intent, set, jobs))) = read else {
            tracing::warn!("Boat job-start facts are unavailable; the sandbox asks again");
            return Err(());
        };
        // A missing scale set gives no pool, so the job gets the safe answer.
        let Some(set) = set else {
            return Ok(BoatJobDecision::Refused {
                reason: RefusalReason::Fork,
            });
        };
        if set.pool == RunnerPool::Private {
            return Ok(BoatJobDecision::GitHubOnly);
        }
        let Some(github_id) = intent.and_then(|intent| intent.github_id) else {
            return Ok(BoatJobDecision::Pending);
        };
        let Some(job) = jobs.into_iter().find(|job| {
            job.phase >= DemandPhase::Started
                && job.runner_github_id == Some(github_id)
                && job.scale_set_id == set.id
        }) else {
            return Ok(BoatJobDecision::Pending);
        };
        let target = ListenerTarget {
            workspace_id: runner.workspace_id,
            organization_id: runner.organization_id,
            scale_set_id: set.id,
        };
        let jit = JitRegistration {
            runner_id: github_id,
            configuration: "".into(),
        };
        let job_ids = JobIdBinding {
            worker_job_id,
            scale_set_job_id: JobId(job.id.to_string()),
        };
        match self.assignments.facts(target, &job, &jit, &job_ids).await {
            Ok(JobPreparationOutcome::Refused { reason, .. }) => {
                Ok(BoatJobDecision::Refused { reason })
            }
            // Boat has no machine cache, so trusted facts also keep GitHub.
            Ok(_) => Ok(BoatJobDecision::GitHubOnly),
            Err(error) => {
                tracing::warn!(%error, "Boat job decision failed; the sandbox asks again");
                Err(())
            }
        }
    }
}
