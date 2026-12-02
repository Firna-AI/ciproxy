//! The public switch adds a second runner group and scale sets, apart from the private pool.

use std::sync::atomic::Ordering;

use ciproxy_github::persistence::session::ListenerTarget;
use ciproxy_store_interface::github::Repository;
use ciproxy_store_interface::organizations::{
    PublicPlacement, PublicRepositories, RepositoryAccess,
};
use ciproxy_store_interface::scale_sets::{RunnerPool, ScaleSet, ScaleSetState};
use ciproxy_store_interface::store::Store;

use super::app_fixture::{Fixture, PUBLIC_GROUP, Policy, repositories};
use super::database::Database;
use super::support::setup;

const ON: PublicRepositories = PublicRepositories {
    allowed: true,
    placement: PublicPlacement::Boat,
};

fn with_public_repository(fixture: &Fixture) {
    let mut visible = repositories();
    visible.push(Repository {
        id: 31,
        full_name: "customer/public".to_owned(),
        private: false,
        default_branch: "main".to_owned(),
    });
    *fixture.remote.repositories.lock().unwrap() = visible;
}

fn switch(store: &dyn Store, target: ListenerTarget, access: RepositoryAccess, allowed: bool) {
    store
        .save_repository_access(
            target.workspace_id,
            target.organization_id,
            &access,
            PublicRepositories {
                allowed,
                placement: PublicPlacement::Boat,
            },
        )
        .unwrap();
}

fn policy(name: &str, allows_public: bool, ids: &[i64], saved_id: Option<i64>) -> Policy {
    Policy {
        name: name.to_owned(),
        allows_public,
        ids: ids.to_vec(),
        saved_id,
    }
}

fn saved(store: &dyn Store, target: ListenerTarget, pool: RunnerPool) -> Vec<ScaleSet> {
    store
        .dashboard_scale_sets(target.workspace_id, target.organization_id)
        .unwrap()
        .into_iter()
        .filter(|set| set.pool == pool)
        .collect()
}

fn state(store: &dyn Store, target: ListenerTarget, set: &ScaleSet) -> ScaleSetState {
    store
        .scale_set_binding(target.workspace_id, target.organization_id, set.id)
        .unwrap()
        .unwrap()
        .state
}

#[tokio::test]
async fn the_switch_off_syncs_only_the_private_group_with_private_repositories() {
    let database = Database::new();
    let target = setup(&*database.store);
    let fixture = Fixture::new();
    with_public_repository(&fixture);
    let app = fixture.app(database.store.clone());
    app.refresh_repositories(19).await.unwrap();
    assert_eq!(
        *fixture.remote.policies.lock().unwrap(),
        vec![policy("ciproxy-3571-17", false, &[23, 29], Some(47))]
    );
    assert_eq!(
        *fixture.resources.ensures.lock().unwrap(),
        vec![("ciproxy".to_owned(), 47, Some(53))]
    );
    assert!(saved(&*database.store, target, RunnerPool::Public).is_empty());
}

#[tokio::test]
async fn the_switch_on_syncs_a_public_group_and_one_scale_set_for_each_label() {
    let database = Database::new();
    let target = setup(&*database.store);
    let fixture = Fixture::new();
    with_public_repository(&fixture);
    let app = fixture.app(database.store.clone());
    switch(&*database.store, target, RepositoryAccess::AllPrivate, true);
    app.refresh_repositories(19).await.unwrap();
    assert_eq!(
        *fixture.remote.policies.lock().unwrap(),
        vec![
            policy("ciproxy-3571-17", false, &[23, 29], Some(47)),
            policy("ciproxy-3571-17-public", true, &[31], None),
        ]
    );
    assert_eq!(
        *fixture.resources.ensures.lock().unwrap(),
        vec![
            ("ciproxy".to_owned(), 47, Some(53)),
            ("ciproxy".to_owned(), PUBLIC_GROUP, None),
        ]
    );
    let private = saved(&*database.store, target, RunnerPool::Private);
    let public = saved(&*database.store, target, RunnerPool::Public);
    assert_eq!(private.len(), 1);
    assert_eq!(
        (
            private[0].id,
            private[0].github_id,
            private[0].runner_group_id
        ),
        (target.scale_set_id, 53, 47)
    );
    assert_eq!(public.len(), 1);
    assert_eq!(public[0].label_id, private[0].label_id);
    assert_eq!(
        (public[0].github_id, public[0].runner_group_id),
        (153, PUBLIC_GROUP)
    );
    assert_ne!(public[0].id, private[0].id);

    fixture.remote.policies.lock().unwrap().clear();
    app.set_repository_access(19, RepositoryAccess::Selected(vec![23, 31, 99]), ON)
        .await
        .unwrap();
    assert_eq!(
        *fixture.remote.policies.lock().unwrap(),
        vec![
            policy("ciproxy-3571-17", false, &[23], Some(47)),
            policy("ciproxy-3571-17-public", true, &[31], Some(PUBLIC_GROUP)),
        ]
    );
    assert_eq!(saved(&*database.store, target, RunnerPool::Public), public);
}

#[tokio::test]
async fn the_switch_off_retires_only_the_public_scale_sets_and_keeps_both_groups() {
    let database = Database::new();
    let target = setup(&*database.store);
    let fixture = Fixture::new();
    with_public_repository(&fixture);
    let app = fixture.app(database.store.clone());
    switch(&*database.store, target, RepositoryAccess::AllPrivate, true);
    app.refresh_repositories(19).await.unwrap();
    let private = saved(&*database.store, target, RunnerPool::Private).remove(0);
    let public = saved(&*database.store, target, RunnerPool::Public).remove(0);

    switch(
        &*database.store,
        target,
        RepositoryAccess::AllPrivate,
        false,
    );
    let store = &*database.store;
    assert_eq!(state(store, target, &public), ScaleSetState::Draining);
    assert_eq!(state(store, target, &private), ScaleSetState::Active);
    let listeners = store
        .listener_scale_sets(target.workspace_id, target.organization_id)
        .unwrap();
    assert_eq!(
        listeners
            .iter()
            .map(|binding| binding.scale_set.id)
            .collect::<Vec<_>>(),
        vec![private.id]
    );
    assert_eq!(
        store.retired_label_workspaces().unwrap(),
        vec![target.workspace_id]
    );

    fixture.remote.policies.lock().unwrap().clear();
    app.refresh_repositories(19).await.unwrap();
    assert_eq!(
        *fixture.remote.policies.lock().unwrap(),
        vec![policy("ciproxy-3571-17", false, &[23, 29], Some(47))]
    );
    assert_eq!(*fixture.resources.removed.lock().unwrap(), vec![153]);
    assert_eq!(state(store, target, &public), ScaleSetState::Removed);
    assert_eq!(state(store, target, &private), ScaleSetState::Active);
    assert_eq!(saved(store, target, RunnerPool::Private), vec![private]);
    assert!(saved(store, target, RunnerPool::Public).is_empty());
    assert!(store.retired_label_workspaces().unwrap().is_empty());

    switch(store, target, RepositoryAccess::AllPrivate, true);
    app.refresh_repositories(19).await.unwrap();
    assert_eq!(
        fixture.remote.policies.lock().unwrap().last(),
        Some(&policy(
            "ciproxy-3571-17-public",
            true,
            &[31],
            Some(PUBLIC_GROUP)
        ))
    );
    let restored = saved(store, target, RunnerPool::Public);
    assert_eq!(restored.len(), 1);
    assert_eq!(restored[0].id, public.id);
    assert_eq!(state(store, target, &restored[0]), ScaleSetState::Active);
}

#[tokio::test]
async fn an_admin_edit_saves_the_switch_only_after_github_accepts_it() {
    let database = Database::new();
    let target = setup(&*database.store);
    let fixture = Fixture::new();
    with_public_repository(&fixture);
    let app = fixture.app(database.store.clone());
    let store = &*database.store;
    let saved_choice = |store: &dyn Store| {
        let organization = store
            .organization(target.workspace_id, target.organization_id)
            .unwrap()
            .unwrap();
        (organization.repositories, organization.public_repositories)
    };
    let before = saved_choice(store);
    assert!(!before.1.allowed);

    fixture
        .remote
        .refuse_public_group
        .store(true, Ordering::SeqCst);
    let machines = PublicRepositories {
        allowed: true,
        placement: PublicPlacement::Machines,
    };
    assert!(
        app.set_repository_access(19, RepositoryAccess::Selected(vec![23, 31]), machines)
            .await
            .is_err()
    );
    assert_eq!(saved_choice(store), before);
    assert_eq!(
        fixture.remote.policies.lock().unwrap().last(),
        Some(&policy("ciproxy-3571-17", false, &[23, 29], Some(47)))
    );
    assert!(saved(store, target, RunnerPool::Public).is_empty());
    let private = saved(store, target, RunnerPool::Private);
    assert_eq!(private.len(), 1);
    assert_eq!(state(store, target, &private[0]), ScaleSetState::Active);

    fixture
        .remote
        .refuse_public_group
        .store(false, Ordering::SeqCst);
    app.set_repository_access(19, RepositoryAccess::Selected(vec![23, 31]), machines)
        .await
        .unwrap();
    assert_eq!(
        saved_choice(store),
        (RepositoryAccess::Selected(vec![23, 31]), machines)
    );
    assert_eq!(saved(store, target, RunnerPool::Public).len(), 1);
}
