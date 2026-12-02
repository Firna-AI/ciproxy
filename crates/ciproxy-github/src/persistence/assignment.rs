//! Tenant-scoped repository snapshots used to prepare agent assignment facts.

use async_trait::async_trait;
use ciproxy_store_interface::error;
use ciproxy_store_interface::github::Repository;
use ciproxy_store_interface::scale_sets::RunnerPool;

use crate::error::Result;
use crate::persistence::session::ListenerTarget;

use super::{StoreAdapter, query};

/// API metadata needed at the assignment boundary.
#[derive(Clone, Debug)]
pub struct AssignmentSnapshot {
    /// Stable GitHub organization identity, not the internal registration UUID.
    pub organization_id: i64,
    /// Repository identities and default branches from the API snapshot.
    pub repositories: Vec<Repository>,
    /// The confirmed workspace tier includes repository Docker persistence.
    pub sticky_docker: bool,
    /// The pool of the target's scale set. The public pool gets the fork rule.
    pub pool: RunnerPool,
}

/// Existing store reads used by the hosted assignment builder.
#[cfg_attr(test, unimock::unimock(api = AssignmentStoreMock))]
#[async_trait]
pub trait AssignmentStore: Send + Sync {
    /// Read only the workspace and organization named by the trusted target.
    async fn snapshot(&self, target: ListenerTarget) -> Result<AssignmentSnapshot>;
}

#[async_trait]
impl AssignmentStore for StoreAdapter {
    async fn snapshot(&self, target: ListenerTarget) -> Result<AssignmentSnapshot> {
        query(self.store.clone(), move |store| {
            let organization = store
                .organization(target.workspace_id, target.organization_id)?
                .ok_or(error::Error::NotFound)?;
            let binding = store
                .scale_set_binding(
                    target.workspace_id,
                    target.organization_id,
                    target.scale_set_id,
                )?
                .ok_or(error::Error::NotFound)?;
            Ok(AssignmentSnapshot {
                organization_id: organization.github_id,
                repositories: store.repositories(target.workspace_id, target.organization_id)?,
                sticky_docker: matches!(
                    store.billing(target.workspace_id)?.state.tier,
                    ciproxy_store_interface::billing::state::Tier::Team
                        | ciproxy_store_interface::billing::state::Tier::Business
                ),
                pool: binding.scale_set.pool,
            })
        })
        .await
    }
}
