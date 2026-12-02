//! The job-start check of a Boat sandbox of the public runner group.
//!
//! A Boat sandbox has no agent. In the public pool, its guest asks the
//! control plane over HTTPS for the decision on its one job, with the
//! sandbox-scoped exit-report token as the bearer token.

use serde::{Deserialize, Serialize};

use crate::guest::JobDecision;
use crate::identifiers::{JobId, RunnerId};
use crate::jobs::RefusalReason;

/// The question that a public-pool Boat sandbox sends when its job starts.
///
/// It carries no runtime token and no other job secret. The bearer token
/// identifies the sandbox, and the control plane reads the job facts from
/// GitHub, never from the sandbox.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct BoatJobStart {
    /// The ciproxy runner of the sandbox. The bearer token must belong to it.
    pub runner_id: RunnerId,
    /// The job UUID that the runner Worker gave to the source hook.
    pub job_id: JobId,
}

/// The answer of the control plane to a [`BoatJobStart`].
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BoatJobDecision {
    /// GitHub has not yet reported the job of this runner. Ask again later.
    Pending,
    /// Run the job with the original GitHub endpoints.
    #[serde(rename = "github_only")]
    GitHubOnly,
    /// Fail the job before its first step.
    Refused {
        /// The rule that refused the job.
        reason: RefusalReason,
    },
}

impl BoatJobDecision {
    /// The source-hook decision, or `None` while the answer is pending.
    pub fn job_decision(self) -> Option<JobDecision> {
        match self {
            Self::Pending => None,
            Self::GitHubOnly => Some(JobDecision::GitHubOnly),
            Self::Refused { reason } => Some(JobDecision::Refused { reason }),
        }
    }
}
