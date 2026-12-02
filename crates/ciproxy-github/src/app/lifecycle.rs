//! Atomic lifecycle state writes and replay even when current state already matches.

use ciproxy_store_interface::github_lifecycle::{GithubLifecycleTarget, GithubLifecycleUpdate};
use ciproxy_store_interface::organizations::{
    AppState, Organization, PublicRepositories, RepositoryAccess,
};

use crate::error::{Error, Result};
use crate::installation_state::InstalledApp;
use crate::persistence::lease::Lease;

use super::webhook::InstallationEvent;
use super::{AppService, InstallationOutcome};

impl AppService {
    pub(super) async fn remove_installation(
        &self,
        event: InstallationEvent,
        lease: &dyn Lease,
    ) -> Result<InstallationOutcome> {
        let Some(mut organization) = self.store.by_installation(event.installation.id).await?
        else {
            self.deliver_lifecycle(event.installation.account.id, lease)
                .await?;
            return Ok(InstallationOutcome::Ignored);
        };
        self.retire_installation(&mut organization, lease).await?;
        Ok(InstallationOutcome::Organization(organization))
    }

    pub(super) async fn retire_installation(
        &self,
        organization: &mut Organization,
        lease: &dyn Lease,
    ) -> Result<()> {
        lease.check().await?;
        *organization = self.outbox.remove(organization, self.runtime.now()).await?;
        self.deliver_lifecycle(organization.github_id, lease).await
    }

    pub(super) async fn lifecycle_event(
        &self,
        event: InstallationEvent,
        current: InstalledApp,
        lease: &dyn Lease,
    ) -> Result<InstallationOutcome> {
        let Some(organization) = self.store.by_installation(event.installation.id).await? else {
            self.deliver_lifecycle(event.installation.account.id, lease)
                .await?;
            return Ok(InstallationOutcome::Ignored);
        };
        if organization.app_state == AppState::Removed {
            self.deliver_lifecycle(organization.github_id, lease)
                .await?;
            return Ok(InstallationOutcome::Ignored);
        }
        let organization = self
            .synchronize(organization, current, None, true, lease)
            .await?;
        Ok(InstallationOutcome::Organization(organization))
    }

    /// Prepare the GitHub resources, then save the lifecycle state.
    ///
    /// An Admin edit carries the access and the public choice. The prepare
    /// step uses the new values, and the store saves them only after the
    /// prepare step succeeds. So a refusal of GitHub keeps the saved values.
    pub(super) async fn synchronize(
        &self,
        organization: Organization,
        current: InstalledApp,
        edit: Option<(RepositoryAccess, PublicRepositories)>,
        notify: bool,
        lease: &dyn Lease,
    ) -> Result<Organization> {
        let editing = edit.is_some();
        let mut desired = organization.clone();
        desired.login = current.account.login;
        desired.app_state = if current.suspended {
            AppState::Suspended
        } else {
            AppState::Active
        };
        if let Some((access, public)) = &edit {
            desired.repositories = access.clone();
            desired.public_repositories = *public;
        }
        let edit = edit.filter(|_| !current.suspended);
        let local = self.store.activation(&organization).await?;
        let target = if current.suspended {
            GithubLifecycleTarget::Suspended
        } else if !local.permits_activation() {
            GithubLifecycleTarget::Inactive
        } else {
            GithubLifecycleTarget::Active(
                self.prepare_edit(&organization, &desired, editing, lease)
                    .await?,
            )
        };
        lease.check().await?;
        let saved = self
            .outbox
            .update(
                &organization,
                GithubLifecycleUpdate {
                    github_id: current.account.id,
                    installation_id: current.id,
                    login: desired.login,
                    repositories: edit.as_ref().map(|(access, _)| access.clone()),
                    public_repositories: edit.map(|(_, public)| public),
                    target,
                    notify,
                },
            )
            .await?;
        self.deliver_lifecycle(saved.github_id, lease).await?;
        if current.suspended && editing {
            return Err(Error::OrganizationInactive);
        }
        Ok(saved)
    }
}
