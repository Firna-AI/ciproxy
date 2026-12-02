//! Leased repository policy for each pool and stable organization-label bindings.

use ciproxy_store_interface::github_lifecycle::GithubPreparedResources;
use ciproxy_store_interface::labels::Label;
use ciproxy_store_interface::organizations::{
    AppState, Organization, PublicRepositories, RepositoryAccess,
};
use ciproxy_store_interface::scale_sets::{RunnerPool, ScaleSet};

use crate::error::{Error, Result};
use crate::persistence::lease::Lease;

use super::AppService;
use super::pools::{PoolGroup, active_pools, group_name, pool_repositories};

impl AppService {
    pub(super) async fn refresh(&self, installation_id: i64) -> Result<()> {
        let Some(locked) = self.locked_registration(installation_id).await? else {
            return Ok(());
        };
        let Some(organization) = locked.organization else {
            self.deliver_lifecycle(locked.current.account.id, &*locked.lease)
                .await?;
            return Ok(());
        };
        if organization.app_state == AppState::Removed {
            self.deliver_lifecycle(organization.github_id, &*locked.lease)
                .await?;
            return Ok(());
        }
        self.synchronize(organization, locked.current, None, false, &*locked.lease)
            .await?;
        Ok(())
    }

    pub(super) async fn change_access(
        &self,
        installation_id: i64,
        access: RepositoryAccess,
        public: PublicRepositories,
    ) -> Result<()> {
        let Some(locked) = self.locked_registration(installation_id).await? else {
            return Err(Error::OrganizationInactive);
        };
        let Some(organization) = locked.organization else {
            return Err(Error::OrganizationInactive);
        };
        if organization.app_state == AppState::Removed {
            self.deliver_lifecycle(organization.github_id, &*locked.lease)
                .await?;
            return Err(Error::OrganizationInactive);
        }
        self.synchronize(
            organization,
            locked.current,
            Some((access, public)),
            false,
            &*locked.lease,
        )
        .await?;
        Ok(())
    }

    pub(super) async fn prepare(
        &self,
        organization: &Organization,
        labels: Vec<Label>,
        lease: &dyn Lease,
    ) -> Result<GithubPreparedResources> {
        lease.check().await?;
        let repositories = self.rest.repositories(organization.installation_id).await?;
        let existing = self.store.scale_sets(organization).await?;
        let mut groups = Vec::new();
        for pool in active_pools(organization) {
            let ids = pool_repositories(organization, &repositories, pool);
            let group_id = self
                .sync_group(organization, &labels, &existing, pool, &ids, lease)
                .await?;
            groups.push(PoolGroup { pool, group_id });
        }
        let api = self.scale_sets.for_organization(organization).await?;
        let scale_sets = self
            .reconcile_bindings(organization, &labels, &existing, &groups, &*api, lease)
            .await?;
        Ok(GithubPreparedResources {
            repositories,
            scale_sets,
        })
    }

    /// Prepare the desired state. When GitHub refuses an Admin edit, put the
    /// saved state back on GitHub, so that each group keeps its saved
    /// repositories, and return the refusal.
    pub(super) async fn prepare_edit(
        &self,
        saved: &Organization,
        desired: &Organization,
        editing: bool,
        lease: &dyn Lease,
    ) -> Result<GithubPreparedResources> {
        let labels = self.store.labels(desired.workspace_id).await?;
        match self.prepare(desired, labels.clone(), lease).await {
            Err(error) if editing => {
                let mut restore = saved.clone();
                restore.login = desired.login.clone();
                restore.app_state = desired.app_state;
                if let Err(restore_error) = self.prepare(&restore, labels, lease).await {
                    tracing::warn!(%restore_error, "the saved repository access waits for the next refresh");
                }
                Err(error)
            }
            prepared => prepared,
        }
    }

    /// Sync the managed group of one pool. Each pool keeps its own group ID.
    async fn sync_group(
        &self,
        organization: &Organization,
        labels: &[Label],
        existing: &[ScaleSet],
        pool: RunnerPool,
        repository_ids: &[i64],
        lease: &dyn Lease,
    ) -> Result<i64> {
        let saved_group = if let Some(set) = existing
            .iter()
            .find(|set| set.pool == pool && labels.iter().any(|label| label.id == set.label_id))
        {
            Some(set.runner_group_id)
        } else {
            self.store
                .runner_group(organization.github_id, pool)
                .await?
        };
        lease.check().await?;
        let group_id = self
            .rest
            .restrict_runner_group(
                organization.installation_id,
                &organization.login,
                &group_name(&self.app_id, organization.github_id, pool),
                pool,
                repository_ids,
                saved_group,
            )
            .await?;
        lease.check().await?;
        Ok(group_id)
    }
}
