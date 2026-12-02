//! Per-organization repository policy, with the public switch and placement.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Repository choice, independent for each organization.
///
/// Public repositories count only while the public switch is on.
#[derive(Deserialize, Serialize, ToSchema)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum RepositorySelection {
    /// Allow every visible repository of an allowed visibility, including
    /// future ones: every private repository, and every public repository
    /// while the public switch is on.
    AllPrivate,
    /// Allow only the supplied stable GitHub repository identities.
    ///
    /// An identity can name a public repository. While the public switch is
    /// off, ciproxy keeps such an identity but gives it no runner.
    Selected {
        /// Repository identities as decimal strings.
        ids: Vec<String>,
    },
}

/// Where the trusted jobs of public repositories run.
#[derive(Clone, Copy, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PublicPlacement {
    /// Boat only. No public job runs on an own machine.
    Boat,
    /// Own machines first, then Boat.
    Machines,
}

/// The public-repository choice of one organization.
#[derive(Clone, Copy, Deserialize, Serialize, ToSchema)]
pub struct PublicRepositoryChoice {
    /// The switch "Also allow public repositories", off by default.
    pub allowed: bool,
    /// Where the trusted jobs of public repositories run, Boat by default.
    pub placement: PublicPlacement,
}

/// An Admin's repository policy for one organization.
///
/// ciproxy saves both values only after GitHub accepts the runner groups and
/// the scale sets. When GitHub refuses, the saved values stay unchanged.
#[derive(Deserialize, Serialize, ToSchema)]
pub struct RepositoryPolicy {
    /// All repositories or the selected ones.
    pub access: RepositorySelection,
    /// The public switch and the public placement.
    pub public_repositories: PublicRepositoryChoice,
}

/// One installation-visible repository.
///
/// A public repository can get a runner only while the public switch is on.
#[derive(Deserialize, Serialize, ToSchema)]
pub struct RepositoryView {
    /// Stable GitHub repository identity as a string.
    pub id: String,
    /// Owner and repository name returned by GitHub.
    pub full_name: String,
    /// Whether GitHub identifies the repository as private.
    pub private: bool,
    /// Whether this repository currently has access: a private repository
    /// that the choice allows, or a public repository that the choice allows
    /// while the public switch is on.
    pub allowed: bool,
}
