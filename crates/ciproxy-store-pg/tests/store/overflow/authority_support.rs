//! Liveness withdrawals exercise the existing startup and atomic-dispatch boundary.

use ciproxy_schema::labels::labels;
use ciproxy_schema::scale_sets::scale_sets;
use ciproxy_store_interface::overflow::admission::{
    PreparedDispatch, ReservationBudget, ReservationOutcome,
};
use ciproxy_store_interface::overflow::record::{StartPhase, StartRecord};
use ciproxy_store_interface::overflow::store::OverflowSession;
use diesel::prelude::*;
use rust_decimal::Decimal;

use super::super::support::{Database, at};

pub(super) fn assert_label_and_binding_liveness(
    database: &mut Database,
    session: &mut dyn OverflowSession,
    record: &StartRecord,
) {
    let mut pending = record.clone();
    let parameters = pending.dispatch.take().unwrap();
    pending.phase = StartPhase::Unsent;
    session.save_start(&pending).unwrap();
    let dispatch = PreparedDispatch {
        parameters,
        starts_at: pending.starts_at,
        budget: ReservationBudget {
            current_month_usd: Decimal::new(462, 3),
            next_month_usd: None,
        },
    };
    for case in [
        "retired label",
        "removed binding",
        "draining public binding",
    ] {
        set_retired(database, record, case, true);
        assert_eq!(
            session.startup_account(record.delivery_id).unwrap(),
            None,
            "{case}"
        );
        assert_eq!(
            session.begin_dispatch(&pending, &dispatch).unwrap(),
            ReservationOutcome::NotPermitted,
            "{case}"
        );
        assert_eq!(session.snapshot().unwrap().starts, [pending.clone()]);
        set_retired(database, record, case, false);
    }
    session.save_start(record).unwrap();
}

/// Retire or restore one authority of the delivery.
///
/// A public-pool binding drains while the public switch of its organization
/// is off, which is the default.
fn set_retired(database: &mut Database, record: &StartRecord, case: &str, retired: bool) {
    let connection = &mut database.connection;
    match case {
        "retired label" => diesel::update(labels::table.find(record.label_id))
            .set(labels::deleted_at.eq(retired.then(at)))
            .execute(connection),
        "removed binding" => diesel::update(scale_sets::table.find(record.scale_set_id))
            .set(scale_sets::remote_removed_at.eq(retired.then(at)))
            .execute(connection),
        _ => diesel::update(scale_sets::table.find(record.scale_set_id))
            .set(scale_sets::pool.eq(if retired { "public" } else { "private" }))
            .execute(connection),
    }
    .unwrap();
}
