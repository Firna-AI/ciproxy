//! The public choice of an organization and the two runner pools of a label.

use ciproxy_store_interface::github_lifecycle::{GithubLifecycleTarget, GithubLifecycleUpdate};
use ciproxy_store_interface::organizations::{
    Organization, PublicPlacement, PublicRepositories, RepositoryAccess,
};
use ciproxy_store_interface::runners::RunnerPlace;
use ciproxy_store_interface::scale_sets::{RegistrationTarget, RunnerPool, ScaleSet};
use uuid::Uuid;

use super::super::support::{Database, machine, runner};
use super::fixtures::registration;

const ON_MACHINES: PublicRepositories = PublicRepositories {
    allowed: true,
    placement: PublicPlacement::Machines,
};

fn saved(database: &Database, organization: &Organization) -> Organization {
    database
        .store
        .organization(organization.workspace_id, organization.id)
        .unwrap()
        .unwrap()
}

#[test]
fn public_choice_round_trips_and_survives_reinstall() {
    let database = Database::new();
    let workspace = database.workspace();
    let organization = database.organization(&workspace);
    assert_eq!(
        saved(&database, &organization).public_repositories,
        PublicRepositories {
            allowed: false,
            placement: PublicPlacement::Boat,
        }
    );
    let selected = RepositoryAccess::Selected(vec![23, 42]);
    database
        .store
        .save_repository_access(workspace.id, organization.id, &selected, ON_MACHINES)
        .unwrap();
    let mut expected = organization.clone();
    expected.repositories = selected;
    expected.public_repositories = ON_MACHINES;
    assert_eq!(saved(&database, &organization), expected);

    database.store.install_organization(&organization).unwrap();
    assert_eq!(saved(&database, &organization), expected);
    database
        .store
        .register_github_installation(&registration(None, &organization, &[], 41))
        .unwrap();
    assert_eq!(saved(&database, &organization), expected);
}

#[test]
fn lifecycle_update_keeps_or_replaces_the_public_choice() {
    let database = Database::new();
    let workspace = database.workspace();
    let organization = database.organization(&workspace);
    database
        .store
        .save_repository_access(
            workspace.id,
            organization.id,
            &RepositoryAccess::AllPrivate,
            ON_MACHINES,
        )
        .unwrap();
    let mut update = GithubLifecycleUpdate {
        github_id: organization.github_id,
        installation_id: organization.installation_id,
        login: organization.login.clone(),
        repositories: None,
        public_repositories: None,
        target: GithubLifecycleTarget::Suspended,
        notify: false,
    };
    let kept = database
        .store
        .update_github_installation(workspace.id, organization.id, &update)
        .unwrap();
    assert_eq!(kept.public_repositories, ON_MACHINES);
    let delivered = database
        .store
        .pending_github_lifecycle(organization.github_id)
        .unwrap();
    assert_eq!(
        delivered
            .last()
            .unwrap()
            .event
            .organization()
            .public_repositories,
        ON_MACHINES
    );
    update.public_repositories = Some(PublicRepositories::default());
    let replaced = database
        .store
        .update_github_installation(workspace.id, organization.id, &update)
        .unwrap();
    assert_eq!(replaced.public_repositories, PublicRepositories::default());
    assert_eq!(
        saved(&database, &organization).public_repositories,
        PublicRepositories::default()
    );
}

fn public_scale_set(private: &ScaleSet) -> ScaleSet {
    ScaleSet {
        id: Uuid::new_v4(),
        github_id: private.github_id ^ 1,
        runner_group_id: 42,
        pool: RunnerPool::Public,
        ..private.clone()
    }
}

#[test]
fn one_label_has_a_scale_set_in_each_pool() {
    let database = Database::new();
    let store = &database.store;
    let workspace = database.workspace();
    let organization = database.organization(&workspace);
    let (label, private) = database.label_and_scale_set(&organization);
    assert_eq!(private.pool, RunnerPool::Private);
    let public = public_scale_set(&private);
    store.create_scale_set(workspace.id, &public).unwrap();
    let mut expected = vec![private.clone(), public.clone()];
    expected.sort_by_key(|set| set.github_id);
    assert_eq!(
        store.scale_sets(workspace.id, organization.id).unwrap(),
        expected
    );
    let duplicate = ScaleSet {
        id: Uuid::new_v4(),
        github_id: 7,
        ..public.clone()
    };
    assert!(store.create_scale_set(workspace.id, &duplicate).is_err());

    let repaired = ScaleSet {
        id: Uuid::new_v4(),
        github_id: 83,
        runner_group_id: 97,
        ..public.clone()
    };
    let saved = store
        .save_github_scale_set(workspace.id, &repaired)
        .unwrap();
    assert_eq!(
        (saved.id, saved.pool, saved.github_id),
        (public.id, RunnerPool::Public, 83)
    );
    let binding = store
        .scale_set_binding(workspace.id, organization.id, public.id)
        .unwrap()
        .unwrap();
    assert_eq!(binding.scale_set, saved);
    assert_eq!(
        store
            .scale_set_binding(workspace.id, organization.id, private.id)
            .unwrap()
            .unwrap()
            .scale_set,
        private
    );

    let machine = machine();
    store.create_machine(workspace.id, &machine).unwrap();
    let runner = runner(
        &label,
        &saved,
        RunnerPlace::Machine {
            machine_id: machine.id,
            first_slot: 0,
        },
    );
    store.create_runner(workspace.id, &runner).unwrap();
    let target = RegistrationTarget::from(&saved);
    store
        .save_runner_registration(workspace.id, runner.id, target, 84)
        .unwrap();
    assert_eq!(
        store
            .runner_registration_target(workspace.id, organization.id, runner.id)
            .unwrap(),
        Some(target)
    );
    assert_eq!(target.pool, RunnerPool::Public);
}

#[test]
fn runner_group_lookup_reads_each_pool_apart() {
    let database = Database::new();
    let store = &database.store;
    let workspace = database.workspace();
    let organization = database.organization(&workspace);
    let (_, private) = database.label_and_scale_set(&organization);
    assert_eq!(
        store
            .github_runner_group(organization.github_id, RunnerPool::Public)
            .unwrap(),
        None
    );
    store
        .create_scale_set(workspace.id, &public_scale_set(&private))
        .unwrap();
    assert_eq!(
        store
            .github_runner_group(organization.github_id, RunnerPool::Private)
            .unwrap(),
        Some(private.runner_group_id)
    );
    assert_eq!(
        store
            .github_runner_group(organization.github_id, RunnerPool::Public)
            .unwrap(),
        Some(42)
    );
}
