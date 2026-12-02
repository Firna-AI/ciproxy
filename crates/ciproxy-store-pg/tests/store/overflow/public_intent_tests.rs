//! A draining public-pool binding saves no new Boat runner intent.

use ciproxy_protocol::resources::VmSize;
use ciproxy_schema::scale_sets::scale_sets;
use ciproxy_store_interface::boat_runtime::BoatRunnerIntent;
use ciproxy_store_interface::error::Error;
use ciproxy_store_interface::organizations::{PublicRepositories, RepositoryAccess};
use diesel::prelude::*;
use uuid::Uuid;

use super::super::support::Database;
use super::support::setup;

#[test]
fn a_public_binding_saves_a_boat_intent_only_while_the_switch_is_on() {
    let mut database = Database::new();
    let (workspace, _, record) = setup(&database);
    let label = database.store.labels(workspace).unwrap().remove(0);
    diesel::update(scale_sets::table.find(record.scale_set_id))
        .set(scale_sets::pool.eq("public"))
        .execute(&mut database.connection)
        .unwrap();
    let intent = |runner_id: Uuid| BoatRunnerIntent {
        registration_scale_set_id: None,
        delivery_id: Uuid::new_v4(),
        runner_id,
        organization_id: record.organization_id,
        label_id: record.label_id,
        label_name: label.name.clone(),
        scale_set_id: record.scale_set_id,
        requested_size: VmSize {
            vcpu: 2,
            memory_bytes: 8_000_000_000,
            disk_bytes: 60_000_000_000,
        },
        size: VmSize {
            vcpu: 8,
            memory_bytes: 16_000_000_000,
            disk_bytes: 111_000_000_000,
        },
        required_root_disk_bytes: record.required_root_disk_bytes,
        github_id: None,
        created_at: record.starts_at,
    };
    let outcome = database
        .store
        .create_boat_runner_intent(workspace, &intent(Uuid::new_v4()));
    assert!(matches!(outcome, Err(Error::Conflict)), "{outcome:?}");

    // "Boat only" is the default placement, and it allows Boat.
    database
        .store
        .save_repository_access(
            workspace,
            record.organization_id,
            &RepositoryAccess::AllPrivate,
            PublicRepositories {
                allowed: true,
                ..PublicRepositories::default()
            },
        )
        .unwrap();
    let runner_id = Uuid::new_v4();
    database
        .store
        .create_boat_runner_intent(workspace, &intent(runner_id))
        .unwrap();
    assert_eq!(
        database
            .store
            .boat_runner_intents(workspace)
            .unwrap()
            .iter()
            .map(|saved| saved.runner_id)
            .collect::<Vec<_>>(),
        vec![runner_id]
    );
}
