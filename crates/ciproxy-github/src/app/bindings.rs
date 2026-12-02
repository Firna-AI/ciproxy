//! One binding reconciliation path for label changes, activation, and retries.

use ciproxy_store_interface::labels::Label;
use ciproxy_store_interface::organizations::{AppState, Organization};
use ciproxy_store_interface::scale_sets::ScaleSet;
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::persistence::lease::Lease;
use crate::scale_sets::ScaleSetApi;

use super::AppService;
use super::pools::{PoolGroup, active_pools};

impl AppService {
    pub(super) async fn validate_label(&self, workspace: Uuid, label: Label) -> Result<()> {
        let mut checked = false;
        for candidate in self
            .store
            .organizations(workspace)
            .await?
            .into_iter()
            .filter(|organization| organization.app_state == AppState::Active)
        {
            let Some(locked) = self.locked_registration(candidate.installation_id).await? else {
                continue;
            };
            let Some(mut organization) = locked.organization else {
                continue;
            };
            if organization.workspace_id != workspace
                || organization.app_state != AppState::Active
                || locked.current.suspended
                || !self.store.activation(&organization).await?.admitted
            {
                continue;
            }
            organization.login = locked.current.account.login;
            let mut labels = self.store.labels(workspace).await?;
            labels.push(label.clone());
            self.prepare(&organization, labels, &*locked.lease).await?;
            checked = true;
        }
        if !checked {
            return Err(Error::OrganizationInactive);
        }
        Ok(())
    }

    pub(super) async fn reconcile_workspace_labels(&self, workspace: Uuid) -> Result<()> {
        let mut failure = None;
        for candidate in self
            .store
            .organizations(workspace)
            .await?
            .into_iter()
            .filter(|organization| organization.app_state == AppState::Active)
        {
            let locked = match self.locked_registration(candidate.installation_id).await {
                Ok(Some(locked)) => locked,
                Ok(None) => continue,
                Err(error) => {
                    failure = Some(error);
                    continue;
                }
            };
            let Some(mut organization) = locked.organization else {
                continue;
            };
            if organization.workspace_id != workspace || organization.app_state != AppState::Active
            {
                continue;
            }
            let result = if self.store.activation(&organization).await?.admitted {
                self.synchronize(organization, locked.current, None, false, &*locked.lease)
                    .await
                    .map(|_| ())
            } else {
                if locked.current.suspended {
                    continue;
                }
                organization.login = locked.current.account.login;
                let api = self.scale_sets.for_organization(&organization).await?;
                let labels = self.store.labels(workspace).await?;
                let bindings = self.store.scale_sets(&organization).await?;
                let pools = active_pools(&organization);
                self.retire_bindings(
                    &organization,
                    &labels,
                    &bindings,
                    &pools,
                    &*api,
                    &*locked.lease,
                )
                .await
                .map(|_| ())
            };
            if let Err(error) = result {
                failure = Some(error);
            }
        }
        if let Some(error) = failure {
            return Err(error);
        }
        Ok(())
    }

    /// Ensure one scale set for each label in the group of each active pool.
    ///
    /// The scale sets of one pool never serve as the previous binding of the
    /// other pool, because the lookup matches the label and the pool.
    pub(super) async fn reconcile_bindings(
        &self,
        organization: &Organization,
        labels: &[Label],
        bindings: &[ScaleSet],
        groups: &[PoolGroup],
        api: &dyn ScaleSetApi,
        lease: &dyn Lease,
    ) -> Result<Vec<ScaleSet>> {
        let pools: Vec<_> = groups.iter().map(|group| group.pool).collect();
        let foreign = self
            .retire_bindings(organization, labels, bindings, &pools, api, lease)
            .await?;
        let requested_labels: Vec<_> = labels.iter().map(|label| label.name.as_str()).collect();
        let mut prepared = Vec::new();
        for &PoolGroup { pool, group_id } in groups {
            for label in labels {
                let previous = bindings
                    .iter()
                    .find(|set| set.label_id == label.id && set.pool == pool);
                let reusable = previous.filter(|set| !foreign.contains(&set.github_id));
                lease.check().await?;
                let mut github_id = api
                    .ensure(
                        &label.name,
                        group_id,
                        reusable.map(|set| set.github_id),
                        &requested_labels,
                    )
                    .await?;
                lease.check().await?;
                let mut attempt = 0;
                while foreign.contains(&github_id) {
                    attempt += 1;
                    let name = format!("ciproxy-retired-{github_id}-{attempt}");
                    api.rename_scale_set(github_id, &name, &requested_labels)
                        .await?;
                    lease.check().await?;
                    github_id = api
                        .ensure(&label.name, group_id, None, &requested_labels)
                        .await?;
                    lease.check().await?;
                }
                prepared.push(ScaleSet {
                    id: previous.map_or_else(|| self.runtime.uuid(), |set| set.id),
                    organization_id: organization.id,
                    label_id: label.id,
                    github_id,
                    runner_group_id: group_id,
                    pool,
                });
            }
        }
        Ok(prepared)
    }
}
