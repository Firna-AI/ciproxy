//! The fork rule of the public runner group, as one pure rule.
//!
//! The runner path, the Boat job-start hook, metering, and the job views
//! derive a refusal from this rule. No caller stores a separate refusal
//! flag. "The fork rule" in `docs/protocol/security.md` gives the decision.

use ciproxy_protocol::jobs::RefusalReason;

use crate::github::RunFacts;
use crate::scale_sets::RunnerPool;

/// Tell if a job of the public runner group is a trusted job.
///
/// A job is trusted only when all of these conditions are true:
///
/// - GitHub gives a head repository for the run: `head_repository` is
///   present.
/// - The id of the head repository is equal to the id of the repository of
///   the run: `head_repository.id == repository.id`.
///
/// The rule compares the stable numeric GitHub ids, never the names, so a
/// rename cannot change the result. The event has no effect: a `push`, a
/// `pull_request`, and a `pull_request_target` run all follow the same
/// comparison. A pull request from a fork has the fork as its head
/// repository, so it is not trusted.
///
/// An equivalent SQL rule on the saved run facts is:
/// `head_repository_id IS NOT NULL AND head_repository_id = repository_id`.
/// A NULL head repository is never trusted.
pub fn public_job_trusted(facts: &RunFacts) -> bool {
    facts
        .head_repository
        .as_ref()
        .is_some_and(|head| head.id == facts.repository.id)
}

/// The refusal of a job, from the pool of its scale set and its run facts.
///
/// - A job of the private pool is never refused by this rule.
/// - A job of the public pool is refused with `RefusalReason::Fork` when
///   its run facts are absent or when [`public_job_trusted`] is false.
///
/// The assignment path also refuses a public-pool job whose repository is
/// missing from the repository snapshot of the organization. That check
/// needs the snapshot at assignment time, so this function cannot see it.
pub fn job_refusal(pool: RunnerPool, facts: Option<&RunFacts>) -> Option<RefusalReason> {
    match pool {
        RunnerPool::Private => None,
        RunnerPool::Public if facts.is_some_and(public_job_trusted) => None,
        RunnerPool::Public => Some(RefusalReason::Fork),
    }
}

#[cfg(test)]
#[path = "_tests_/fork_rule_tests.rs"]
mod fork_rule_tests;
