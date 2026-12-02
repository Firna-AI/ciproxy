//! Organization installation records and data-retention queries.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::Result;

/// The GitHub App state for an organization.
#[derive(
    Clone,
    Copy,
    Debug,
    Deserialize,
    Eq,
    PartialEq,
    Serialize,
    strum::EnumString,
    strum::IntoStaticStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum AppState {
    /// GitHub permits normal App access.
    Active,
    /// GitHub temporarily suspended App access.
    Suspended,
    /// Routing is disabled by owner removal or an intentional workspace take-out.
    Removed,
}

/// The repositories of one organization that may use ciproxy.
///
/// Public repositories count only while `PublicRepositories::allowed` is true.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum RepositoryAccess {
    /// Every visible repository of an allowed visibility, also a future one.
    ///
    /// Private repositories are always allowed. Public repositories are
    /// allowed only while the public switch is on. The name stays for
    /// compatibility with saved values.
    AllPrivate,
    /// Only the named GitHub repository identifiers.
    ///
    /// An identifier can name a public repository. It counts only while the
    /// public switch is on.
    Selected(Vec<i64>),
}

/// Where the trusted jobs of public repositories run.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    Deserialize,
    Eq,
    PartialEq,
    Serialize,
    strum::EnumString,
    strum::IntoStaticStr,
)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum PublicPlacement {
    /// Boat sandboxes only. No public job runs on an own machine.
    #[default]
    Boat,
    /// Own machines first, then Boat, as for private jobs.
    Machines,
}

/// The public-repository choice of one organization.
///
/// The default is off, with Boat only.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct PublicRepositories {
    /// The switch "Also allow public repositories".
    pub allowed: bool,
    /// Where the trusted jobs of public repositories run.
    pub placement: PublicPlacement,
}

/// A current or retained GitHub registration in one workspace.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Organization {
    /// The registration identifier, preserved with this workspace's history.
    pub id: Uuid,
    /// The workspace that owns this current or retained registration.
    pub workspace_id: Uuid,
    /// The GitHub organization identifier.
    pub github_id: i64,
    /// The GitHub organization login.
    pub login: String,
    /// The latest GitHub App installation identifier.
    pub installation_id: i64,
    /// The current App state.
    pub app_state: AppState,
    /// The organization's allowed repositories.
    pub repositories: RepositoryAccess,
    /// The public switch and the public placement.
    ///
    /// Older saved lifecycle events have no value, so they read the default.
    #[serde(default)]
    pub public_repositories: PublicRepositories,
    /// When GitHub removed the App.
    pub removed_at: Option<DateTime<Utc>>,
    /// When retained data becomes eligible for deletion.
    pub delete_after: Option<DateTime<Utc>>,
}

/// Queries for organization records and removal bookkeeping.
pub trait OrganizationStore: Send + Sync {
    /// Insert or reinstall an organization while preserving retained data.
    fn install_organization(&self, organization: &Organization) -> Result<()>;
    /// Read an organization by its internal identifier.
    fn organization(
        &self,
        workspace_id: Uuid,
        organization_id: Uuid,
    ) -> Result<Option<Organization>>;
    /// Read current and retained registrations owned by one workspace.
    fn organizations(&self, workspace_id: Uuid) -> Result<Vec<Organization>>;
    /// Read current and retained registrations for a trusted GitHub identity.
    ///
    /// The caller selects the workspace according to the install intent.
    fn organizations_by_github_id(&self, github_id: i64) -> Result<Vec<Organization>>;
    /// Find the organization named by a verified GitHub installation event.
    fn organization_by_installation_id(&self, installation_id: i64)
    -> Result<Option<Organization>>;
    /// Change suspension without revoking credentials or deleting data.
    fn set_app_suspended(
        &self,
        workspace_id: Uuid,
        organization_id: Uuid,
        suspended: bool,
    ) -> Result<()>;
    /// Replace repository access and the public choice together.
    ///
    /// A reinstall keeps both saved values.
    fn save_repository_access(
        &self,
        workspace_id: Uuid,
        organization_id: Uuid,
        repositories: &RepositoryAccess,
        public: PublicRepositories,
    ) -> Result<()>;
    /// Record App removal while preserving live sandbox cleanup access.
    ///
    /// Shared execution credentials stay while another organization remains.
    /// The last removal revokes execution access and starts workspace retention.
    /// Repeated removal keeps the original retention deadline.
    fn record_app_removal(
        &self,
        workspace_id: Uuid,
        organization_id: Uuid,
        at: DateTime<Utc>,
    ) -> Result<()>;
    /// Delete expired organization data without deleting shared workspace data.
    fn purge_removed_organizations(&self, workspace_id: Uuid, at: DateTime<Utc>) -> Result<usize>;
}

#[cfg(test)]
#[path = "_tests_/organizations_tests.rs"]
mod organizations_tests;
