//! Public-pool jobs stay out of the savings totals, and refused jobs are no start.

use ciproxy_store_interface::metering::facts::{JobPlace, UsageJob, WorkspaceUsage};
use ciproxy_store_interface::metering::history::Period;
use ciproxy_store_interface::metering::totals::{AccountedJob, StartTotal};

use crate::report::range::DateRange;
use crate::report::runtime::{accounting_deltas, daily_totals, removal_deltas, start_deltas};
use crate::report::savings::{ReportInput, savings_report};
use crate::test_support::{at, catalog, free_history, job, plan, range, usd};
use crate::usage::{PaymentNotice, workspace_usage};

fn public(id: u128, refused: bool) -> UsageJob {
    let mut value = job(
        id,
        "2026-11-04T10:00:00Z",
        Some("2026-11-04T10:06:00Z"),
        JobPlace::Boat,
    );
    value.public = true;
    value.refused = refused;
    value
}

fn accounted(job: UsageJob) -> AccountedJob {
    AccountedJob {
        job,
        observed_at: at("2026-11-04T12:00:00Z"),
    }
}

fn bounds() -> DateRange {
    range("2026-11-04", "2026-11-05")
}

#[test]
fn a_trusted_public_job_adds_only_its_count_to_the_daily_totals() {
    let private = job(
        1,
        "2026-11-04T10:00:00Z",
        Some("2026-11-04T10:03:00Z"),
        JobPlace::Boat,
    );
    let days = daily_totals(
        &[private, public(2, false), public(3, true)],
        bounds(),
        at("2026-11-04T12:00:00Z"),
    );
    let size = &days[0].sizes[0];
    assert_eq!(days[0].sizes.len(), 1);
    assert_eq!(
        (size.boat.starts, size.boat.minutes, size.public_starts),
        (1, usd("3"), 1)
    );
    assert_eq!(size.machines.starts, 0);
}

#[test]
fn a_refused_job_adds_and_removes_no_start_and_no_total() {
    let refused = accounted(public(1, true));
    assert_eq!(start_deltas(None, &refused, bounds()), vec![]);
    assert_eq!(accounting_deltas(None, &refused, bounds()), vec![]);
    assert_eq!(removal_deltas(&refused, bounds()), (vec![], vec![]));
}

#[test]
fn a_trusted_public_job_is_a_start_and_its_cursor_subtracts_what_it_added() {
    let trusted = accounted(public(1, false));
    assert_eq!(
        start_deltas(None, &trusted, bounds()),
        vec![StartTotal {
            taken_at: at("2026-11-04T10:00:00Z"),
            starts: 1,
        }]
    );
    let added = accounting_deltas(None, &trusted, bounds());
    assert_eq!(added.len(), 1);
    assert_eq!(
        (
            added[0].public_starts,
            added[0].boat_starts,
            added[0].boat_minutes
        ),
        (1, 0, usd("0"))
    );
    let (removed, starts) = removal_deltas(&trusted, bounds());
    assert_eq!(removed.len(), 1);
    assert_eq!((removed[0].public_starts, removed[0].boat_starts), (-1, 0));
    assert_eq!(starts[0].starts, -1);
}

#[test]
fn new_facts_that_refuse_a_job_retract_its_start_and_its_count() {
    let trusted = accounted(public(1, false));
    let refused = accounted(public(1, true));
    let starts = start_deltas(Some(&trusted), &refused, bounds());
    assert_eq!(starts[0].starts, -1);
    let changes = accounting_deltas(Some(&trusted), &refused, bounds());
    assert_eq!(changes[0].public_starts, -1);
}

#[test]
fn live_counts_leave_out_refused_jobs_and_refused_cursors() {
    let period = Period {
        starts_at: at("2026-11-04T00:00:00Z"),
        ends_at: at("2026-12-04T00:00:00Z"),
    };
    let facts = WorkspaceUsage {
        jobs: vec![
            public(1, true),
            public(2, false),
            job(3, "2026-11-04T10:00:00Z", None, JobPlace::Machine),
        ],
        accounted_jobs: vec![accounted(public(1, true))],
        organizations: 1,
        ..WorkspaceUsage::default()
    };
    let usage = workspace_usage(
        &facts,
        period,
        plan(ciproxy_store_interface::billing::state::Tier::Free),
        at("2026-11-04T12:00:00Z"),
        PaymentNotice::None,
    );
    assert_eq!(usage.starts, 2);
}

#[test]
fn the_report_counts_the_public_jobs_that_it_leaves_out() {
    let days = daily_totals(
        &[public(1, false), public(2, false), public(3, true)],
        bounds(),
        at("2026-11-05T00:00:00Z"),
    );
    let costs = free_history();
    let lists = [
        catalog(crate::report::catalog::Alternative::Blacksmith, "0.2"),
        catalog(crate::report::catalog::Alternative::Github, "0.4"),
    ];
    let report = savings_report(ReportInput {
        range: bounds(),
        at: at("2026-11-05T00:00:00Z"),
        days: &days,
        machines: &[],
        costs: &costs,
        price_lists: &lists,
    });
    assert_eq!(report.public_jobs_left_out, 2);
    assert_eq!((report.machines.starts, report.boat.starts), (0, 0));
    assert_eq!(report.boat.minutes, usd("0"));
    assert_eq!(report.comparisons[0].usd, Some(usd("0")));
}
