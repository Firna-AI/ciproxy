//! The platform of a label and of a machine stays as it was at creation.

use ciproxy_protocol::platform::{Platform, Virtualization};
use ciproxy_store_interface::error::Error;
use ciproxy_store_interface::gateway::Contact;
use ciproxy_store_interface::labels::{Label, WhenNothingFits};
use ciproxy_store_interface::vm_size::VmSize;
use uuid::Uuid;

use super::gateway_support::registration;
use super::support::{Database, at, hash};

#[test]
fn keeps_the_platform_of_a_label_after_an_update() {
    let database = Database::new();
    for (platform, name) in [
        (Platform::MacosArm64, "ciproxy-macos"),
        (Platform::LinuxArm64, "ciproxy-arm64"),
    ] {
        assert_label_round_trip(&database, platform, name);
    }
}

fn assert_label_round_trip(database: &Database, platform: Platform, name: &str) {
    let workspace = database.workspace();
    let mut label = Label {
        id: Uuid::new_v4(),
        name: name.to_owned(),
        platform,
        size: VmSize {
            vcpus: 2,
            memory_gb: 8,
            disk_gb: 20,
        },
        allow_machines: true,
        allow_boat: false,
        when_nothing_fits: WhenNothingFits::Wait,
    };
    let created = database.store.create_label(workspace.id, &label);
    assert!(matches!(created, Ok(())), "{platform:?}: {created:?}");
    label.platform = Platform::LinuxX64;
    label.size.vcpus = 4;
    database.store.update_label(workspace.id, &label).unwrap();
    let labels = database.store.labels(workspace.id);
    assert!(
        matches!(&labels, Ok(labels) if labels.len() == 1),
        "{platform:?}: {labels:?}"
    );
    let saved = labels.unwrap().remove(0);
    assert_eq!((saved.platform, saved.size.vcpus), (platform, 4));
}

#[test]
fn keeps_the_platform_of_registration_and_refuses_a_contact_with_another() {
    let database = Database::new();
    for (platform, virtualization) in [
        (Platform::MacosArm64, Virtualization::EntitlementMissing),
        (Platform::LinuxArm64, Virtualization::Available),
    ] {
        assert_machine_round_trip(&database, platform, virtualization);
    }
}

fn assert_machine_round_trip(
    database: &Database,
    platform: Platform,
    virtualization: Virtualization,
) {
    let workspace = database.workspace();
    let token_hash = hash();
    database
        .store
        .issue_install_token(workspace.id, Uuid::new_v4(), &token_hash, at())
        .unwrap();
    let mut registration = registration(workspace.id, token_hash);
    registration.contact.report.hardware.platform = platform;
    registration.contact.report.hardware.virtualization = virtualization;
    let registered = database.store.register_machine(&registration);
    assert!(
        matches!(registered, Ok(true)),
        "{platform:?}: {registered:?}"
    );
    let machines = database.store.machines(workspace.id);
    assert!(
        matches!(&machines, Ok(machines) if machines.len() == 1),
        "{platform:?}: {machines:?}"
    );
    let machine = machines.unwrap().remove(0);
    assert_eq!(
        (machine.platform, machine.virtualization),
        (platform, virtualization)
    );

    let mut contact = Contact {
        session_id: Uuid::new_v4(),
        ..registration.contact.clone()
    };
    let connected = database
        .store
        .connect_machine(
            workspace.id,
            machine.id,
            &registration.credential_hash,
            &contact,
        )
        .unwrap();
    assert_eq!(connected.map(|machine| machine.platform), Some(platform));
    contact.report.hardware.processor = "updated processor".into();
    database
        .store
        .record_contact(workspace.id, machine.id, &contact)
        .unwrap();

    let mut linux = contact.clone();
    linux.report.hardware.platform = Platform::LinuxX64;
    assert!(matches!(
        database
            .store
            .record_contact(workspace.id, registration.machine_id, &linux),
        Err(Error::InvalidValue)
    ));
    assert!(matches!(
        database.store.connect_machine(
            workspace.id,
            registration.machine_id,
            &registration.credential_hash,
            &Contact {
                session_id: Uuid::new_v4(),
                ..linux
            },
        ),
        Err(Error::InvalidValue)
    ));

    let mut changed = database.store.machines(workspace.id).unwrap().remove(0);
    changed.platform = Platform::LinuxX64;
    database
        .store
        .update_machine(workspace.id, &changed)
        .unwrap();
    let saved = database.store.machines(workspace.id).unwrap().remove(0);
    assert_eq!(saved.platform, platform);
    let report = database.store.machine_snapshots(workspace.id).unwrap()[0]
        .report
        .clone()
        .unwrap()
        .report;
    assert_eq!(report.hardware, contact.report.hardware);
}
