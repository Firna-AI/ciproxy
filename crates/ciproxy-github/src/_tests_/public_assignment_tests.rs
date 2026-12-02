//! The fork rule at the assignment boundary, for each runner pool.

use std::sync::Arc;

use ciproxy_protocol::agent::JobPreparationOutcome;
use ciproxy_protocol::identifiers::OrganizationId;
use ciproxy_protocol::jobs::RefusalReason;
use ciproxy_store_interface::github::{GithubJob, Repository, RepositoryIdentity};
use ciproxy_store_interface::scale_sets::RunnerPool;
use secrecy::SecretString;
use unimock::{MockFn, Unimock, matching};

use crate::assignments::{AssignmentService, JobAssignments};
use crate::persistence::assignment::{AssignmentSnapshot, AssignmentStoreMock};
use crate::scale_sets::JitRegistration;

use super::assignment_tests::{binding, job};
use super::support::{repositories, target};

fn identity(id: i64, full_name: &str) -> RepositoryIdentity {
    RepositoryIdentity {
        id,
        full_name: full_name.to_owned(),
    }
}

/// A job of the public repository 29 with the given event and head.
fn public_job(event: &str, head: Option<RepositoryIdentity>) -> GithubJob {
    let mut job = job();
    job.repository = "customer/public".into();
    job.facts.repository = identity(29, "customer/public");
    job.facts.event = event.to_owned();
    job.facts.head_repository = head;
    job
}

async fn outcome(
    pool: RunnerPool,
    snapshot: Vec<Repository>,
    job: &GithubJob,
) -> JobPreparationOutcome {
    let service = AssignmentService {
        store: Arc::new(Unimock::new(
            AssignmentStoreMock::snapshot
                .some_call(matching!(_))
                .returns(Ok(AssignmentSnapshot {
                    sticky_docker: false,
                    organization_id: 17,
                    repositories: snapshot,
                    pool,
                })),
        )),
    };
    let jit = JitRegistration {
        runner_id: 71,
        configuration: SecretString::from("secret-jit"),
    };
    service
        .facts(target(), job, &jit, &binding())
        .await
        .unwrap()
}

fn refused() -> JobPreparationOutcome {
    JobPreparationOutcome::Refused {
        organization_id: OrganizationId("17".into()),
        reason: RefusalReason::Fork,
    }
}

fn trusted(outcome: &JobPreparationOutcome) -> bool {
    matches!(outcome, JobPreparationOutcome::TrustedFacts { .. })
}

#[tokio::test]
async fn the_public_pool_trusts_push_and_same_repository_pull_requests() {
    for event in ["push", "pull_request"] {
        let job = public_job(event, Some(identity(29, "customer/public")));
        let result = outcome(RunnerPool::Public, repositories(), &job).await;
        assert!(trusted(&result), "{event}: {result:?}");
    }
}

#[tokio::test]
async fn the_public_pool_refuses_fork_jobs_with_every_event() {
    for event in ["pull_request", "pull_request_target"] {
        let job = public_job(event, Some(identity(41, "stranger/public")));
        assert_eq!(
            outcome(RunnerPool::Public, repositories(), &job).await,
            refused(),
            "{event}"
        );
    }
}

#[tokio::test]
async fn the_public_pool_refuses_a_run_with_no_head_repository() {
    let job = public_job("push", None);
    assert_eq!(
        outcome(RunnerPool::Public, repositories(), &job).await,
        refused()
    );
}

#[tokio::test]
async fn the_public_pool_refuses_a_trusted_job_of_an_unknown_repository() {
    let job = public_job("push", Some(identity(29, "customer/public")));
    assert_eq!(outcome(RunnerPool::Public, vec![], &job).await, refused());
}

#[tokio::test]
async fn the_private_pool_keeps_its_rules_for_fork_facts() {
    let job = public_job("pull_request_target", Some(identity(41, "stranger/public")));
    let result = outcome(RunnerPool::Private, repositories(), &job).await;
    assert!(trusted(&result), "{result:?}");
    let result = outcome(RunnerPool::Private, vec![], &job).await;
    assert_eq!(
        result,
        JobPreparationOutcome::GitHubOnly {
            organization_id: OrganizationId("17".into())
        }
    );
}

#[tokio::test]
async fn a_repository_that_turned_public_keeps_the_private_pool_rules() {
    let mut snapshot = repositories();
    snapshot[0].private = false;
    let mut job = job();
    job.facts.head_repository = Some(identity(41, "stranger/private"));
    let result = outcome(RunnerPool::Private, snapshot, &job).await;
    assert!(trusted(&result), "{result:?}");
}
