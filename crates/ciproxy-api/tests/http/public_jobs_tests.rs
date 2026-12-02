//! Refused public-pool jobs on the job pages, and public jobs out of savings.

use axum::http::StatusCode;
use ciproxy_store_interface::dashboard::records::Role;
use ciproxy_store_interface::github::{DemandPhase, RepositoryIdentity};
use ciproxy_store_interface::runners::{Runner, RunnerPlace};
use ciproxy_store_interface::scale_sets::{RunnerPool, ScaleSet};
use serde_json::Value;
use uuid::Uuid;

use super::fixture_io::json;
use super::m18_jobs_support::{demand, runner};
use super::m18_stripe::Stripe;
use super::m18_support::Pages;

/// Save a Boat runner of a public-pool scale set.
fn public_runner(pages: &Pages, template: &Runner, public: &ScaleSet, github: i64) -> Runner {
    let value = Runner {
        id: Uuid::new_v4(),
        scale_set_id: public.id,
        github_id: Some(github),
        place: RunnerPlace::Boat {
            key_id: None,
            sandbox_id: format!("sandbox-{github}"),
            size_name: "actual-medium".into(),
        },
        ..template.clone()
    };
    pages
        .fixture
        .database
        .store
        .create_runner(pages.fixture.workspace, &value)
        .unwrap();
    value
}

fn find<'a>(jobs: &'a Value, run: &str) -> &'a Value {
    jobs.as_array()
        .unwrap()
        .iter()
        .find(|job| job["github_url"].as_str().unwrap().contains(run))
        .unwrap()
}

#[tokio::test]
async fn a_fork_job_of_the_public_pool_shows_its_refusal_and_counts_no_start() {
    let stripe = Stripe::new();
    let pages = Pages::new(stripe.provider());
    let admin = pages.fixture.login(7, Some(Role::Admin)).await;
    let store = &pages.fixture.database.store;
    let own = runner(&pages, None, 2003);
    let private = store
        .scale_sets(pages.fixture.workspace, pages.fixture.organization.id)
        .unwrap()
        .remove(0);
    let public = ScaleSet {
        id: Uuid::new_v4(),
        github_id: private.github_id + 1000,
        runner_group_id: private.runner_group_id + 1,
        pool: RunnerPool::Public,
        ..private.clone()
    };
    store
        .create_scale_set(pages.fixture.workspace, &public)
        .unwrap();
    let completed = |runner: &Runner, run: i64, head: Option<i64>| {
        let mut job = demand(
            &pages,
            runner,
            None,
            DemandPhase::Completed,
            Some("2026-11-06T11:58:30Z"),
            Some("2026-11-06T11:59:30Z"),
        );
        job.run_id = run;
        job.facts.id = run;
        job.facts.head_repository = head.map(|id| RepositoryIdentity {
            id,
            full_name: format!("someone/{id}"),
        });
        store
            .save_github_job(pages.fixture.workspace, &job, job.completed_at.unwrap())
            .unwrap();
    };
    completed(&public_runner(&pages, &own, &public, 2001), 7001, None);
    completed(&public_runner(&pages, &own, &public, 2002), 7002, Some(10));
    completed(&own, 7003, Some(99));

    let history = json(
        pages
            .request(Some(&admin), "GET", "/jobs/history", None)
            .await,
    )
    .await;
    let refused = find(&history["jobs"], "/runs/7001");
    assert_eq!(refused["refusal"], "fork");
    assert_eq!(refused["counts_as_start"], false);
    for run in ["/runs/7002", "/runs/7003"] {
        let job = find(&history["jobs"], run);
        assert_eq!(job["refusal"], Value::Null);
        assert_eq!(job["counts_as_start"], true);
    }
    let detail = json(
        pages
            .request(
                Some(&admin),
                "GET",
                &format!("/jobs/{}", refused["id"].as_str().unwrap()),
                None,
            )
            .await,
    )
    .await;
    assert_eq!(detail["job"]["refusal"], "fork");
    assert_eq!(detail["job"]["counts_as_start"], false);

    let response = pages.request(Some(&admin), "GET", "/savings", None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let savings = json(response).await;
    assert_eq!(savings["public_jobs_left_out"], "1");
    assert_eq!(savings["boat"]["starts"], "1");
    assert_eq!(savings["boat"]["minutes"], "1");
}
