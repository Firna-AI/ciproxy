//! The job-start check between a public-pool Boat sandbox and the control
//! plane.

use serde_json::json;

use crate::boat::{BoatJobDecision, BoatJobStart};
use crate::guest::JobDecision;
use crate::jobs::RefusalReason;

use super::assertions::snapshot;
use super::fixtures;

#[test]
fn job_start_carries_only_the_runner_and_the_worker_job() {
    let start = BoatJobStart {
        runner_id: fixtures::runner_id(),
        job_id: fixtures::job_id(),
    };
    let value = serde_json::to_value(&start).unwrap();
    assert_eq!(value, json!({"runner_id": "runner-1", "job_id": "job-1"}));
    assert_eq!(
        serde_json::from_value::<BoatJobStart>(value).unwrap(),
        start
    );
    insta::with_settings!({
        prepend_module_to_snapshot => false,
        description => "JSON for boat_job_start; no runtime token or job secret.",
    }, {
        insta::assert_json_snapshot!("boat_job_start", start);
    });
}

#[test]
fn pending_answer_has_no_source_hook_decision() {
    snapshot("boat_job_pending", "pending", BoatJobDecision::Pending);
    assert_eq!(BoatJobDecision::Pending.job_decision(), None);
}

#[test]
fn github_only_answer_becomes_the_github_only_decision() {
    snapshot(
        "boat_job_github_only",
        "github_only",
        BoatJobDecision::GitHubOnly,
    );
    assert_eq!(
        BoatJobDecision::GitHubOnly.job_decision(),
        Some(JobDecision::GitHubOnly)
    );
}

#[test]
fn refused_answer_becomes_the_refused_decision() {
    let refused = BoatJobDecision::Refused {
        reason: RefusalReason::Fork,
    };
    snapshot("boat_job_refused", "refused", refused.clone());
    assert_eq!(
        refused.job_decision(),
        Some(JobDecision::Refused {
            reason: RefusalReason::Fork
        })
    );
}
