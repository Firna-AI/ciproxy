//! Each row of the fork rule, for both runner pools.

use ciproxy_protocol::jobs::RefusalReason;

use crate::fork_rule::{job_refusal, public_job_trusted};
use crate::github::{RepositoryIdentity, RunFacts};
use crate::scale_sets::RunnerPool;

fn identity(id: i64, full_name: &str) -> RepositoryIdentity {
    RepositoryIdentity {
        id,
        full_name: full_name.to_owned(),
    }
}

fn facts(event: &str, head: Option<RepositoryIdentity>) -> RunFacts {
    RunFacts {
        id: 31,
        repository: identity(23, "customer/public"),
        event: event.to_owned(),
        head_branch: Some("main".to_owned()),
        head_sha: "abc".to_owned(),
        head_repository: head,
    }
}

fn rows() -> Vec<(&'static str, RunFacts, bool)> {
    vec![
        (
            "push",
            facts("push", Some(identity(23, "customer/public"))),
            true,
        ),
        (
            "same-repository pull request",
            facts("pull_request", Some(identity(23, "customer/public"))),
            true,
        ),
        (
            "fork pull request",
            facts("pull_request", Some(identity(29, "stranger/public"))),
            false,
        ),
        (
            "pull_request_target from a fork",
            facts("pull_request_target", Some(identity(29, "stranger/public"))),
            false,
        ),
        ("missing head repository", facts("push", None), false),
        (
            "fork with the same name",
            facts("pull_request", Some(identity(29, "customer/public"))),
            false,
        ),
    ]
}

#[test]
fn the_public_pool_trusts_only_a_head_repository_equal_to_the_run_repository() {
    for (row, facts, trusted) in rows() {
        assert_eq!(public_job_trusted(&facts), trusted, "{row}");
        assert_eq!(
            job_refusal(RunnerPool::Public, Some(&facts)),
            (!trusted).then_some(RefusalReason::Fork),
            "{row}"
        );
    }
}

#[test]
fn the_public_pool_refuses_a_job_with_no_run_facts() {
    assert_eq!(
        job_refusal(RunnerPool::Public, None),
        Some(RefusalReason::Fork)
    );
}

#[test]
fn the_private_pool_never_refuses_by_the_fork_rule() {
    for (row, facts, _) in rows() {
        assert_eq!(
            job_refusal(RunnerPool::Private, Some(&facts)),
            None,
            "{row}"
        );
    }
    assert_eq!(job_refusal(RunnerPool::Private, None), None);
}
