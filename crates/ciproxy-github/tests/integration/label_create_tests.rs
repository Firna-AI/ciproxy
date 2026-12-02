//! Label creation through the GitHub App and PostgreSQL.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use async_trait::async_trait;
use ciproxy_github::error::{CreateLabelError, Error, Result};
use ciproxy_github::scale_sets::{JitRegistration, MessageQueue, ScaleSetApi, ScaleSetFactory};
use ciproxy_protocol::platform::Platform;
use ciproxy_store_interface::labels::{CheckedLabel, Label, WhenNothingFits};
use ciproxy_store_interface::organizations::Organization;
use ciproxy_store_interface::store::Store;
use ciproxy_store_interface::vm_size::VmSize;
use uuid::Uuid;

use super::app_fixture::Fixture;
use super::database::Database;
use super::fake_http::Server;
use super::resource_fixture::Resources;
use super::support::{Factory, id, setup};

#[tokio::test]
async fn accepted_name_saves_label_and_scale_set() {
    let database = Database::new();
    let target = setup(&*database.store);
    let fixture = Fixture::new();
    let app = fixture.app(database.store.clone());

    let result = app
        .create_label(target.workspace_id, new_label("ciproxy-large"))
        .await;
    assert!(matches!(result, Ok(())), "label create failed: {result:?}");
    assert_large_label_saved(&*database.store, target.workspace_id);
    let binding = database
        .store
        .dashboard_scale_sets(target.workspace_id, target.organization_id)
        .unwrap()
        .into_iter()
        .find(|set| set.label_id == id(88))
        .map(|set| (set.github_id, set.runner_group_id));
    assert_eq!(binding, Some((61, 47)));
}

#[tokio::test]
async fn github_refusal_returns_message_and_leaves_label_unsaved() {
    let database = Database::new();
    let target = setup(&*database.store);
    let fixture = Fixture::new();
    let server = Server::start(None).await;
    server.state.resource.set_id.store(0, Ordering::SeqCst);
    *server.state.resource.label_refusal.lock().unwrap() =
        Some("GitHub will not accept this scale-set name.");
    let app = fixture.app_with_ports(
        database.store.clone(),
        fixture.state.clone(),
        Arc::new(CandidateFactory {
            existing: fixture.resources.clone(),
            sdk: Factory(server.origin.clone()),
        }),
    );

    let result = app
        .create_label(target.workspace_id, new_label("ciproxy-refused"))
        .await;
    assert!(
        matches!(&result, Err(CreateLabelError::Refused { message })
            if message == "GitHub will not accept this scale-set name."),
        "expected GitHub's refusal message, got {result:?}"
    );
    assert_only_seeded_label(&*database.store, target.workspace_id);
}

#[tokio::test]
async fn saved_scale_set_refusal_leaves_new_label_unsaved() {
    let database = Database::new();
    let target = setup(&*database.store);
    let fixture = Fixture::new();
    let server = Server::start(None).await;
    server.state.resource.set_id.store(0, Ordering::SeqCst);
    *server.state.resource.label_refusal.lock().unwrap() =
        Some("GitHub will not restore the saved scale set.");
    let app = fixture.app_with_ports(
        database.store.clone(),
        fixture.state.clone(),
        Arc::new(Factory(server.origin.clone())),
    );

    let result = app
        .create_label(target.workspace_id, new_label("ciproxy-large"))
        .await;
    assert!(
        matches!(&result, Err(CreateLabelError::Unchecked(Error::ScaleSetRefused { name, message }))
            if name == "ciproxy" && message == "GitHub will not restore the saved scale set."),
        "expected an unchecked name after the saved scale-set refusal, got {result:?}"
    );
    assert_only_seeded_label(&*database.store, target.workspace_id);
}

#[tokio::test]
async fn unavailable_github_leaves_label_unsaved() {
    let database = Database::new();
    let target = setup(&*database.store);
    let fixture = Fixture::new();
    let app = fixture.app(database.store.clone());
    fixture.resources.fail_next.store(true, Ordering::SeqCst);

    let result = app
        .create_label(target.workspace_id, new_label("ciproxy-large"))
        .await;
    assert!(
        matches!(
            result,
            Err(CreateLabelError::Unchecked(Error::AccessUnavailable(503)))
        ),
        "expected an unavailable name check, got {result:?}"
    );
    assert_only_seeded_label(&*database.store, target.workspace_id);
}

#[tokio::test]
async fn taken_name_returns_store_conflict_and_keeps_one_label() {
    let database = Database::new();
    let target = setup(&*database.store);
    let fixture = Fixture::new();
    let app = fixture.app(database.store.clone());

    let result = app
        .create_label(target.workspace_id, new_label("ciproxy"))
        .await;
    assert!(
        matches!(
            result,
            Err(CreateLabelError::NotSaved(
                ciproxy_store_interface::error::Error::Conflict
            ))
        ),
        "expected a store name conflict, got {result:?}"
    );
    assert_only_seeded_label(&*database.store, target.workspace_id);
}

#[tokio::test]
async fn reconcile_failure_keeps_the_new_label_saved() {
    let database = Database::new();
    let target = setup(&*database.store);
    let fixture = Fixture::new();
    let app = fixture.app(database.store.clone());
    let first_reconcile_call = 3;
    fixture
        .resources
        .fail_on_ensure
        .store(first_reconcile_call, Ordering::SeqCst);

    let result = app
        .create_label(target.workspace_id, new_label("ciproxy-large"))
        .await;
    assert!(
        matches!(
            result,
            Err(CreateLabelError::Unreconciled(Error::AccessUnavailable(
                503
            )))
        ),
        "expected a reconciliation failure after the store write, got {result:?}"
    );
    assert_large_label_saved(&*database.store, target.workspace_id);
}

fn new_label(name: &str) -> CheckedLabel {
    CheckedLabel::new(Label {
        id: id(88),
        name: name.to_owned(),
        platform: Platform::LinuxX64,
        size: VmSize {
            vcpus: 4,
            memory_gb: 16,
            disk_gb: 120,
        },
        allow_machines: false,
        allow_boat: true,
        when_nothing_fits: WhenNothingFits::LargestBoat,
    })
    .unwrap()
}

fn assert_large_label_saved(store: &dyn Store, workspace_id: Uuid) {
    let saved = store
        .labels(workspace_id)
        .unwrap()
        .into_iter()
        .find(|label| label.id == id(88));
    assert_eq!(
        saved,
        Some(Label {
            id: id(88),
            name: "ciproxy-large".to_owned(),
            platform: Platform::LinuxX64,
            size: VmSize {
                vcpus: 4,
                memory_gb: 16,
                disk_gb: 120,
            },
            allow_machines: false,
            allow_boat: true,
            when_nothing_fits: WhenNothingFits::LargestBoat,
        })
    );
}

fn assert_only_seeded_label(store: &dyn Store, workspace_id: Uuid) {
    let labels = store.labels(workspace_id).unwrap();
    let keys: Vec<_> = labels
        .iter()
        .map(|label| (label.id, label.name.as_str()))
        .collect();
    assert_eq!(keys, [(id(2), "ciproxy")]);
}

struct CandidateFactory {
    existing: Arc<Resources>,
    sdk: Factory,
}

#[async_trait]
impl ScaleSetFactory for CandidateFactory {
    async fn for_organization(&self, organization: &Organization) -> Result<Arc<dyn ScaleSetApi>> {
        Ok(Arc::new(CandidateApi {
            existing: self.existing.clone(),
            sdk: self.sdk.for_organization(organization).await?,
        }))
    }
}

struct CandidateApi {
    existing: Arc<Resources>,
    sdk: Arc<dyn ScaleSetApi>,
}

#[async_trait]
impl ScaleSetApi for CandidateApi {
    async fn ensure(
        &self,
        label: &str,
        group: i64,
        saved: Option<i64>,
        requested_labels: &[&str],
    ) -> Result<i64> {
        let api: &dyn ScaleSetApi = if saved.is_some() {
            &*self.existing
        } else {
            &*self.sdk
        };
        api.ensure(label, group, saved, requested_labels).await
    }

    async fn open(&self, id: i64, owner: &str) -> Result<Box<dyn MessageQueue>> {
        self.sdk.open(id, owner).await
    }

    async fn register(&self, id: i64, name: &str) -> Result<JitRegistration> {
        self.sdk.register(id, name).await
    }

    async fn remove_runner(&self, id: i64) -> Result<()> {
        self.sdk.remove_runner(id).await
    }

    async fn find_runner(&self, name: &str) -> Result<Option<i64>> {
        self.sdk.find_runner(name).await
    }

    async fn remove_scale_set(&self, id: i64) -> Result<()> {
        self.sdk.remove_scale_set(id).await
    }

    async fn rename_scale_set(&self, id: i64, name: &str, requested_labels: &[&str]) -> Result<()> {
        self.sdk.rename_scale_set(id, name, requested_labels).await
    }
}
