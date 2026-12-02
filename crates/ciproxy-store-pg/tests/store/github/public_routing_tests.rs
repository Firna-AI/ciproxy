//! The public switch and placement limit the routing input and own starts.

use ciproxy_store_interface::error::Error;
use ciproxy_store_interface::organizations::{
    Organization, PublicPlacement, PublicRepositories, RepositoryAccess,
};
use ciproxy_store_interface::own_runners::OwnRunner;
use ciproxy_store_interface::runners::{RunnerPlace, RunnerState};
use ciproxy_store_interface::scale_sets::{RunnerPool, ScaleSet};
use uuid::Uuid;

use super::super::support::{Database, at, machine, runner};

fn choose(database: &Database, organization: &Organization, allowed: bool, machines: bool) {
    let placement = if machines {
        PublicPlacement::Machines
    } else {
        PublicPlacement::Boat
    };
    database
        .store
        .save_repository_access(
            organization.workspace_id,
            organization.id,
            &RepositoryAccess::AllPrivate,
            PublicRepositories { allowed, placement },
        )
        .unwrap();
}

#[test]
fn a_public_binding_gets_own_starts_only_while_allowed_on_machines() {
    let database = Database::new();
    let store = &database.store;
    let workspace = database.workspace();
    let organization = database.organization(&workspace);
    let (label, private) = database.label_and_scale_set(&organization);
    let public = ScaleSet {
        id: Uuid::new_v4(),
        github_id: private.github_id ^ 1,
        runner_group_id: 42,
        pool: RunnerPool::Public,
        ..private.clone()
    };
    store.create_scale_set(workspace.id, &public).unwrap();
    let machine = machine();
    store.create_machine(workspace.id, &machine).unwrap();
    let start = |set: &ScaleSet, slot: i32| {
        let mut held = runner(
            &label,
            set,
            RunnerPlace::Machine {
                machine_id: machine.id,
                first_slot: slot,
            },
        );
        held.state = RunnerState::Starting;
        held.github_id = None;
        store.create_own_runner(
            workspace.id,
            &OwnRunner {
                worker_job_id: None,
                registration_scale_set_id: None,
                requested_size: label.size,
                slot_indices: vec![u64::try_from(slot).unwrap()],
                runner: held,
                label_name: label.name.clone(),
                command_id: Uuid::new_v4(),
                issued_at: at(),
                acknowledged: false,
                confirmed_at: None,
            },
        )
    };
    let live = || {
        store
            .own_routing_snapshot(workspace.id)
            .unwrap()
            .scale_sets
            .into_iter()
            .map(|set| set.pool)
            .collect::<Vec<_>>()
    };

    // The switch is off, so the public binding drains.
    assert_eq!(live(), vec![RunnerPool::Private]);
    let outcome = start(&public, 0);
    assert!(
        matches!(outcome, Err(Error::InvalidReference)),
        "{outcome:?}"
    );

    choose(&database, &organization, true, false);
    let mut pools = live();
    pools.sort_by_key(|pool| *pool == RunnerPool::Public);
    assert_eq!(pools, vec![RunnerPool::Private, RunnerPool::Public]);
    let outcome = start(&public, 0);
    assert!(
        matches!(outcome, Err(Error::InvalidReference)),
        "Boat only: {outcome:?}"
    );

    choose(&database, &organization, true, true);
    start(&public, 0).unwrap();
    start(&private, 1).unwrap();
    assert_eq!(store.own_runners(workspace.id).unwrap().len(), 2);
}
