//! Typed remote scale-set controls for App service integration scenarios.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use ciproxy_github::error::{Error, Result};
use ciproxy_github::installation_state::InstalledApp;
use ciproxy_github::scale_sets::{JitRegistration, MessageQueue, ScaleSetApi, ScaleSetFactory};
use ciproxy_store_interface::billing::state::Tier;
use ciproxy_store_interface::dashboard::records::{Membership, User};
use ciproxy_store_interface::installation_association::SignedInstallation;
use ciproxy_store_interface::installation_links::InstallationAttempt;
use ciproxy_store_interface::installation_results::InstallationResultDelivery;
use ciproxy_store_interface::organizations::Organization;
use ciproxy_store_interface::organizations::{AppState, RepositoryAccess};
use ciproxy_store_interface::store::Store;
use uuid::Uuid;

use super::app_fixture::at;

/// The explicit-target scenarios need actual current membership, Admin, and paid capacity.
pub(super) fn seed_target_authority(store: &dyn Store, workspace: Uuid, requester: i64) {
    let organization = Organization {
        id: Uuid::new_v4(),
        workspace_id: workspace,
        github_id: 5000,
        login: "existing-target-member".to_owned(),
        installation_id: 5001,
        app_state: AppState::Active,
        repositories: RepositoryAccess::AllPrivate,
        removed_at: None,
        delete_after: None,
    };
    store.install_organization(&organization).unwrap();
    store
        .ensure_dashboard_initial_admin(workspace, requester, at())
        .unwrap();
    store
        .save_dashboard_user(
            &User {
                id: Uuid::new_v4(),
                github_id: requester,
                login: "target-admin".to_owned(),
                avatar_url: "https://github.example/avatar".to_owned(),
                credentials: vec![1],
                checked_at: at(),
            },
            &[Membership {
                github_id: organization.github_id,
                owner: false,
            }],
        )
        .unwrap();
    let mut billing = store.try_lock_billing(workspace).unwrap().unwrap();
    let mut record = billing.record().unwrap().state;
    record.tier = Tier::Team;
    billing
        .commit(Some(&record), None, false, false, at())
        .unwrap();
}

/// Prepare actual signed Add proof and choice before App event replay.
pub(super) fn seed_installation_choice(
    store: &dyn Store,
    installation: &InstalledApp,
    workspace: Uuid,
    requester: i64,
) {
    let attempt = InstallationAttempt {
        id: Uuid::new_v4(),
        state_digest: Uuid::new_v4().as_bytes().to_vec(),
        requester_id: requester,
        direct: false,
        installation_id: None,
    };
    store.begin_installation_attempt(&attempt).unwrap();
    let mut claim = store
        .associate_signed_installation(&SignedInstallation {
            id: Uuid::new_v4(),
            installation_id: installation.id,
            github_id: installation.account.id,
            login: installation.account.login.clone(),
            requester_id: requester,
        })
        .unwrap();
    claim.user_verified = true;
    claim.verified_at = Some(at());
    let claim = store
        .save_installation_claim(
            &claim,
            Some(attempt.id),
            InstallationResultDelivery::Untracked,
        )
        .unwrap();
    store
        .offer_installation_workspaces(claim.id, requester, &[workspace])
        .unwrap();
    store
        .choose_installation_workspace(claim.id, requester, workspace)
        .unwrap();
}

pub(super) struct Resources {
    pub(super) base_id: AtomicI64,
    pub(super) ensures: Mutex<Vec<(String, i64, Option<i64>)>>,
    pub(super) fail_next: AtomicBool,
    /// Fail this one-based `ensure` call. A value of zero disables the failure.
    pub(super) fail_on_ensure: AtomicUsize,
    ensure_calls: AtomicUsize,
    names: Mutex<BTreeMap<String, i64>>,
    retired: Mutex<BTreeSet<i64>>,
}
impl Resources {
    pub(super) fn new() -> Self {
        Self {
            base_id: AtomicI64::new(53),
            ensures: Mutex::new(vec![]),
            fail_next: AtomicBool::new(false),
            fail_on_ensure: AtomicUsize::new(0),
            ensure_calls: AtomicUsize::new(0),
            names: Mutex::new(BTreeMap::new()),
            retired: Mutex::new(BTreeSet::new()),
        }
    }
}
#[async_trait]
impl ScaleSetApi for Resources {
    async fn find_runner(&self, _name: &str) -> Result<Option<i64>> {
        Ok(None)
    }
    async fn ensure(&self, label: &str, group: i64, saved: Option<i64>, _: &[&str]) -> Result<i64> {
        let call = self.ensure_calls.fetch_add(1, Ordering::SeqCst) + 1;
        if self.fail_next.swap(false, Ordering::SeqCst)
            || self.fail_on_ensure.load(Ordering::SeqCst) == call
        {
            return Err(Error::AccessUnavailable(503));
        }
        self.ensures
            .lock()
            .unwrap()
            .push((label.to_owned(), group, saved));
        let canonical = match label {
            "ciproxy" => self.base_id.load(Ordering::SeqCst),
            "ciproxy-medium" => 59,
            "ciproxy-large" => 61,
            "ciproxy-macos" => 67,
            "ciproxy-macos-medium" => 71,
            _ => return Err(Error::AccessUnavailable(422)),
        };
        let mut names = self.names.lock().unwrap();
        let mut retired = self.retired.lock().unwrap();
        let id = if let Some(id) = saved.filter(|id| retired.remove(id)) {
            id
        } else if let Some(id) = names.get(label) {
            *id
        } else if retired.contains(&canonical) {
            canonical + 30
        } else {
            canonical
        };
        names.insert(label.to_owned(), id);
        Ok(id)
    }
    async fn open(&self, _: i64, _: &str) -> Result<Box<dyn MessageQueue>> {
        Err(Error::AccessUnavailable(501))
    }
    async fn register(&self, _: i64, _: &str) -> Result<JitRegistration> {
        Err(Error::AccessUnavailable(501))
    }
    async fn remove_runner(&self, _: i64) -> Result<()> {
        Err(Error::AccessUnavailable(501))
    }
    async fn remove_scale_set(&self, _: i64) -> Result<()> {
        Err(Error::AccessUnavailable(501))
    }
    async fn rename_scale_set(&self, id: i64, _: &str, _: &[&str]) -> Result<()> {
        self.names.lock().unwrap().retain(|_, value| *value != id);
        self.retired.lock().unwrap().insert(id);
        Ok(())
    }
}

pub(super) struct ResourceFactory(pub(super) Arc<Resources>);

#[async_trait]
impl ScaleSetFactory for ResourceFactory {
    async fn for_organization(&self, _: &Organization) -> Result<Arc<dyn ScaleSetApi>> {
        Ok(self.0.clone())
    }
}
