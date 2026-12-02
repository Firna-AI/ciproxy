//! Boat admission checks the platform even when the stored switch is on.

use ciproxy_schema::labels::labels;
use ciproxy_store_interface::error::Error;
use ciproxy_store_interface::overflow::record::{EncryptedLaunch, StartPhase, StartRecord};
use ciproxy_store_interface::secrets::TokenHash;
use diesel::prelude::*;
use uuid::Uuid;

use super::super::support::Database;
use super::support::{runner_intent, setup};

const CASES: [(&str, bool); 3] = [
    ("linux_x64", true),
    ("linux_arm64", false),
    ("macos_arm64", false),
];

fn set_platform(database: &mut Database, label_id: Uuid, platform: &str) {
    diesel::update(labels::table.find(label_id))
        .set((labels::platform.eq(platform), labels::allow_boat.eq(true)))
        .execute(&mut database.connection)
        .unwrap();
}

#[test]
fn boat_delivery_authority_requires_a_served_platform() {
    let mut database = Database::new();
    for (platform, permitted) in CASES {
        let (workspace, account, mut saved) = setup(&database);
        saved.phase = StartPhase::Unsent;
        saved.dispatch = None;
        let launch = EncryptedLaunch(vec![1]);
        let mut session = database.store.lock_overflow(workspace).unwrap();
        assert!(
            session
                .save_pending(
                    &saved,
                    &launch,
                    &TokenHash::new(workspace.as_bytes().to_vec())
                )
                .unwrap()
        );
        set_platform(&mut database, saved.label_id, platform);
        let new = StartRecord {
            delivery_id: Uuid::new_v4(),
            runner_id: Uuid::new_v4(),
            ..saved.clone()
        };
        assert_eq!(
            session
                .save_pending(
                    &new,
                    &launch,
                    &TokenHash::new(new.delivery_id.as_bytes().to_vec())
                )
                .unwrap(),
            permitted,
            "{platform}: new request"
        );
        assert_eq!(
            session.startup_account(saved.delivery_id).unwrap(),
            permitted.then_some(account),
            "{platform}: saved delivery"
        );
    }
}

#[test]
fn boat_runner_intents_require_a_served_platform() {
    let mut database = Database::new();
    for (platform, permitted) in CASES {
        let (workspace, _, record) = setup(&database);
        set_platform(&mut database, record.label_id, platform);
        let intent = runner_intent(&database, workspace, &record);
        let result = database.store.create_boat_runner_intent(workspace, &intent);
        assert!(
            matches!(
                (permitted, &result),
                (true, Ok(())) | (false, Err(Error::Conflict))
            ),
            "{platform}: {result:?}"
        );
        let expected = Vec::from_iter(permitted.then_some(intent));
        assert_eq!(
            database.store.boat_runner_intents(workspace).unwrap(),
            expected,
            "{platform}"
        );
    }
}
