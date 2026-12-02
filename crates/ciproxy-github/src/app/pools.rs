//! The two managed runner groups of an organization and their repositories.

use ciproxy_store_interface::github::Repository;
use ciproxy_store_interface::organizations::{Organization, RepositoryAccess};
use ciproxy_store_interface::scale_sets::RunnerPool;

use super::AppId;

/// The managed runner group of one pool, after its sync on GitHub.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct PoolGroup {
    /// The pool that the group serves.
    pub(crate) pool: RunnerPool,
    /// The GitHub runner group identifier.
    pub(crate) group_id: i64,
}

/// The pools that an organization keeps scale sets in.
///
/// The private pool is always active. The public pool is active only while
/// the switch "Also allow public repositories" is on.
pub(crate) fn active_pools(organization: &Organization) -> Vec<RunnerPool> {
    let mut pools = vec![RunnerPool::Private];
    if organization.public_repositories.allowed {
        pools.push(RunnerPool::Public);
    }
    pools
}

/// The managed group name of one pool, from the GitHub App ID of this
/// environment and the stable GitHub organization ID. The App ID keeps the
/// groups of two environments in one organization apart.
pub(crate) fn group_name(app_id: &AppId, github_id: i64, pool: RunnerPool) -> String {
    let app_id = app_id.as_str();
    match pool {
        RunnerPool::Private => format!("ciproxy-{app_id}-{github_id}"),
        RunnerPool::Public => format!("ciproxy-{app_id}-{github_id}-public"),
    }
}

/// The repository IDs that the group of one pool holds.
///
/// The private group holds the private repositories that the access allows.
/// The public group holds the public repositories that the access allows,
/// and none while the public switch is off. `AllPrivate` allows every
/// visible repository of the visibility of the pool. `Selected` allows only
/// the named IDs.
pub(crate) fn pool_repositories(
    organization: &Organization,
    repositories: &[Repository],
    pool: RunnerPool,
) -> Vec<i64> {
    if pool == RunnerPool::Public && !organization.public_repositories.allowed {
        return vec![];
    }
    repositories
        .iter()
        .filter(|repository| repository.private == (pool == RunnerPool::Private))
        .filter(|repository| match &organization.repositories {
            RepositoryAccess::AllPrivate => true,
            RepositoryAccess::Selected(ids) => ids.contains(&repository.id),
        })
        .map(|repository| repository.id)
        .collect()
}
