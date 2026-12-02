//! Safe, source-preserving failures for GitHub integration boundaries.

use std::error;
use std::fmt;
use std::panic::Location;

use chrono::{DateTime, Utc};

/// Text that only the owning workspace may see.
///
/// Hosted logs must hide it to keep workspace names and provider details private.
pub struct WorkspaceText(String);

impl WorkspaceText {
    /// Wrap text for the workspace that owns it.
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    /// Read the text for use on behalf of the workspace.
    pub fn for_workspace(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for WorkspaceText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("WorkspaceText(..)")
    }
}

/// A failure that callers can handle without inspecting text.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The webhook did not authenticate with the configured secret.
    #[error("[github] webhook signature is invalid")]
    InvalidSignature,
    /// GitHub cannot authorize this operation with the current installation.
    #[error("[github] installation access is unavailable: HTTP {0}")]
    AccessUnavailable(u16),
    /// GitHub requires the webhook recovery worker to wait before more calls.
    #[error("[github] webhook delivery API is rate limited")]
    DeliveryThrottled {
        /// Provider delay in seconds, preferred over the reset time.
        retry_after_seconds: Option<u64>,
        /// Primary rate-limit reset, used only when the budget is exhausted.
        reset_at: Option<DateTime<Utc>>,
    },
    /// GitHub has not made a new installation visible yet.
    #[error("[github] installation is not visible yet")]
    InstallationPending,
    /// Another listener owns the scale set's database session lock.
    #[error("[github] scale set session is already owned")]
    SessionOwned,
    /// The saved remote ID or organization login changed during a live session.
    #[error("[github] restart scale-set listener from {opened} to {current}")]
    ScaleSetRestart {
        /// The remote ID used by the live session.
        opened: i64,
        /// The current remote ID. It can match opened when only the login changed.
        current: i64,
    },
    /// GitHub no longer has the remote scale set; reconcile before retry.
    #[error("[github] scale set {scale_set_id} is missing")]
    ScaleSetMissing {
        /// The missing remote identifier.
        scale_set_id: i64,
    },
    /// A live remote resource would need a move that has not been proven.
    #[error(
        "[github] scale set {scale_set_id} belongs to group {actual_group}, expected {expected_group}"
    )]
    ScaleSetGroupChanged {
        /// The retained remote scale set.
        scale_set_id: i64,
        /// The managed group of the organization now.
        expected_group: i64,
        /// The different group still reported by GitHub.
        actual_group: i64,
    },
    /// GitHub refused to create a scale set for this name.
    #[error("[github] GitHub refused to create a scale set")]
    ScaleSetRefused {
        /// The scale-set name in the creation request.
        name: WorkspaceText,
        /// Validation message from GitHub.
        message: WorkspaceText,
    },
    /// A message omits metadata required to persist correct demand.
    #[error("[github] job message has no scale-set assignment time")]
    MissingAssignmentTime,
    /// A stale listener cannot start runners after removal or suspension.
    #[error("[github] organization cannot receive runners")]
    OrganizationInactive,
    /// A verified registration already belongs to another workspace.
    #[error("[github] organization belongs to another workspace")]
    WorkspaceConflict,
    /// GitHub refused to remove a runner that is executing a job.
    #[error("[github] runner is executing a job")]
    RunnerBusy,
    /// An unhandled source failure, with redacted diagnostic output.
    #[error("[github/internal] {0}")]
    Internal(#[from] InternalError),
}

/// A result from the GitHub integration.
pub type Result<T> = std::result::Result<T, Error>;

/// A failure from creating a workspace label.
#[derive(Debug, thiserror::Error)]
pub enum CreateLabelError {
    /// GitHub refused the name before the store write.
    #[error("[github] GitHub refused the label name")]
    Refused {
        /// Validation message from GitHub.
        message: WorkspaceText,
    },
    /// The name check failed before the store write.
    #[error("[github] could not check the label name")]
    Unchecked(#[source] Error),
    /// The store could not save the label.
    #[error("[github] could not save the label")]
    NotSaved(#[source] ciproxy_store_interface::error::Error),
    /// The store saved the label, but scale-set reconciliation failed.
    #[error("[github] could not reconcile scale sets for the saved label")]
    Unreconciled(#[source] Error),
}

/// An original error whose display never includes credentials or bodies.
#[derive(thiserror::Error)]
#[error("GitHub operation failed at {location}")]
pub struct InternalError {
    #[source]
    source: Box<dyn error::Error + Send + Sync>,
    location: &'static Location<'static>,
}

impl fmt::Debug for InternalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("InternalError")
            .field("location", &self.location)
            .finish_non_exhaustive()
    }
}

/// Capture the original source at a safe boundary.
pub trait ResultExt<T> {
    /// Preserve source and caller without exposing source text in diagnostics.
    #[track_caller]
    fn internal(self) -> Result<T>;
}

impl<T, E> ResultExt<T> for std::result::Result<T, E>
where
    E: Into<Box<dyn error::Error + Send + Sync>>,
{
    #[track_caller]
    fn internal(self) -> Result<T> {
        match self {
            Ok(value) => Ok(value),
            Err(source) => Err(Error::Internal(InternalError {
                source: source.into(),
                location: Location::caller(),
            })),
        }
    }
}

#[cfg(test)]
#[path = "_tests_/error_tests.rs"]
mod error_tests;
