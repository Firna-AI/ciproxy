//! Retirement of the bindings of deleted labels, inactive pools, and other workspaces.

use ciproxy_store_interface::labels::Label;
use ciproxy_store_interface::organizations::Organization;
use ciproxy_store_interface::scale_sets::{RunnerPool, ScaleSet, ScaleSetState};

use crate::error::Result;
use crate::persistence::lease::Lease;
use crate::persistence::session::ListenerTarget;
use crate::scale_sets::ScaleSetApi;
use crate::scale_sets::ownership::quarantine_name;

use super::AppService;

/// A deleted label drains its binding in the store. An inactive pool also
/// retires an active binding, because the switch can change before the store
/// saves it. A removed binding needs no more work.
fn retiring(state: ScaleSetState, pool_off: bool) -> bool {
    match state {
        ScaleSetState::Draining => true,
        ScaleSetState::Active => pool_off,
        ScaleSetState::Removed => false,
    }
}

impl AppService {
    /// Retire the bindings of a deleted label or of an inactive pool.
    ///
    /// A binding of an active pool with a current label stays untouched, so
    /// the retirement of one pool never changes the other pool. Foreign
    /// ownership is by workspace, not by name: the public set of a label has
    /// the name of the private set, in another group of the same workspace.
    pub(super) async fn retire_bindings(
        &self,
        organization: &Organization,
        labels: &[Label],
        bindings: &[ScaleSet],
        pools: &[RunnerPool],
        api: &dyn ScaleSetApi,
        lease: &dyn Lease,
    ) -> Result<Vec<i64>> {
        let requested_labels: Vec<_> = labels.iter().map(|label| label.name.as_str()).collect();
        let foreign = self
            .retire_foreign_bindings(organization, &requested_labels, bindings, api, lease)
            .await?;
        for set in bindings.iter().filter(|set| {
            !foreign.contains(&set.github_id)
                && (!labels.iter().any(|label| label.id == set.label_id)
                    || !pools.contains(&set.pool))
        }) {
            let pool_off = !pools.contains(&set.pool);
            let target = ListenerTarget {
                workspace_id: organization.workspace_id,
                organization_id: organization.id,
                scale_set_id: set.id,
            };
            lease.check().await?;
            let Some(binding) = self.store.binding(target).await? else {
                continue;
            };
            if !retiring(binding.state, pool_off) {
                continue;
            }
            let lock = if binding.has_tracked_jobs {
                None
            } else {
                self.store.lock_binding(target).await?
            };
            if let Some(lock) = lock {
                let Some(binding) = self.store.binding(target).await? else {
                    continue;
                };
                if !retiring(binding.state, pool_off) {
                    continue;
                }
                if !binding.has_tracked_jobs {
                    lease.check().await?;
                    lock.check().await?;
                    api.remove_scale_set(binding.scale_set.github_id).await?;
                    lock.check().await?;
                    lease.check().await?;
                    self.store
                        .complete_binding(
                            organization.workspace_id,
                            binding.scale_set,
                            self.runtime.now(),
                        )
                        .await?;
                    continue;
                }
            }
            lease.check().await?;
            let name = format!("ciproxy-retired-{}", set.id.simple());
            api.rename_scale_set(set.github_id, &name, &requested_labels)
                .await?;
            lease.check().await?;
        }
        Ok(foreign)
    }

    /// Isolate saved foreign ownership without deleting retained runners or work.
    async fn retire_foreign_bindings(
        &self,
        organization: &Organization,
        requested_labels: &[&str],
        bindings: &[ScaleSet],
        api: &dyn ScaleSetApi,
        lease: &dyn Lease,
    ) -> Result<Vec<i64>> {
        let mut owners: Vec<_> = bindings
            .iter()
            .cloned()
            .map(|set| (organization.workspace_id, set))
            .collect();
        for registration in self.store.by_github_id(organization.github_id).await? {
            if registration.id != organization.id {
                owners.extend(
                    self.store
                        .scale_sets(&registration)
                        .await?
                        .into_iter()
                        .map(|set| (registration.workspace_id, set)),
                );
            }
        }
        owners.sort_by_key(|(_, set)| set.github_id);
        let mut retired = Vec::new();
        for (workspace, set) in owners
            .iter()
            .filter(|(workspace, _)| *workspace != organization.workspace_id)
        {
            if retired.contains(&set.github_id) {
                continue;
            }
            let shared = owners
                .iter()
                .any(|(owner, other)| owner != workspace && other.github_id == set.github_id);
            let base = if shared {
                quarantine_name(set.github_id)
            } else {
                format!("ciproxy-retired-{}", set.id.simple())
            };
            lease.check().await?;
            api.rename_scale_set(set.github_id, &base, requested_labels)
                .await?;
            lease.check().await?;
            retired.push(set.github_id);
        }
        Ok(retired)
    }
}
