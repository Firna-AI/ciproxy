//! The public placement of an organization and the public runner pool.

use std::time::Duration;

use ciproxy_protocol::identifiers::{LabelName, MachineId, OrganizationId, RunnerId};
use ciproxy_protocol::platform::Platform;
use ciproxy_protocol::resources::{Slots, VmSize};

use crate::actions::{Action, Destination, StartReason, StartRunner, StopReason};
use crate::boat::BoatSizeId;
use crate::decision::decide;
use crate::snapshot::{RunnerState, Snapshot, WaitingJob};

use super::fixtures::{allocated, public_target, runner, running, small, snapshot, start};

/// A workspace whose label `ciproxy` also has a public target for "a".
fn public_snapshot() -> Snapshot {
    let mut state = snapshot();
    state.labels[0].targets.push(public_target("a", "ciproxy"));
    state
}

fn public_job(age: u64) -> WaitingJob {
    WaitingJob {
        target: public_target("a", "ciproxy"),
        queued_at: Duration::from_secs(100 - age),
    }
}

fn public_start(size: VmSize, destination: Destination, reason: StartReason) -> Action {
    Action::StartRunner(Box::new(StartRunner {
        platform: Platform::LinuxX64,
        target: public_target("a", "ciproxy"),
        organization_id: OrganizationId("a".into()),
        label: LabelName("ciproxy".into()),
        requested_size: size,
        size: allocated(size),
        destination,
        reason,
    }))
}

fn public_runner(id: &str) -> crate::snapshot::Runner {
    let mut idle = runner(id, "a", "ciproxy", RunnerState::Ready);
    idle.target = Some(public_target("a", "ciproxy"));
    idle
}

fn machine() -> Destination {
    Destination::Machine(MachineId("machine".into()))
}

fn boat_small() -> Destination {
    Destination::Boat(BoatSizeId("small".into()))
}

#[test]
fn boat_only_starts_boat_at_once_also_with_free_own_slots() {
    let mut state = public_snapshot();
    state.queue = vec![public_job(0)];
    assert_eq!(
        decide(&state),
        vec![public_start(
            small(),
            boat_small(),
            StartReason::PublicBoatOnly
        )]
    );
}

#[test]
fn boat_only_leaves_the_job_queued_when_boat_cannot_take_it() {
    let mut no_boat = public_snapshot();
    no_boat.queue = vec![public_job(100)];
    no_boat.labels[0].destinations.boat = false;
    assert_eq!(decide(&no_boat), vec![]);

    let mut spent = public_snapshot();
    spent.queue = vec![public_job(100)];
    spent.boat.spend.spent = spent.boat.spend.limit;
    assert_eq!(decide(&spent), vec![]);

    let mut disabled = public_snapshot();
    disabled.queue = vec![public_job(100)];
    disabled.boat.enabled = false;
    assert_eq!(decide(&disabled), vec![]);
}

#[test]
fn boat_only_job_keeps_no_own_capacity_from_warm_runners() {
    let mut state = public_snapshot();
    state.labels[0].destinations.boat = false;
    state.queue = vec![public_job(100)];
    state.machines[0].warm_count = 1;
    state.machines[0].warm_allocation = vec![OrganizationId("a".into())];
    assert_eq!(
        decide(&state),
        vec![start(
            "a",
            "ciproxy",
            small(),
            machine(),
            StartReason::WarmPool
        )]
    );
}

#[test]
fn machines_placement_follows_the_private_rules() {
    let mut state = public_snapshot();
    state.public_on_machines = vec![OrganizationId("a".into())];
    state.queue = vec![public_job(0)];
    assert_eq!(
        decide(&state),
        vec![public_start(
            small(),
            machine(),
            StartReason::OwnMachineCapacity
        )]
    );

    state.machines[0].runners = vec![running("busy")];
    state.machines[0].capacity = Slots::for_vm(small());
    assert_eq!(decide(&state), vec![], "the overflow wait applies");
    state.queue = vec![public_job(30)];
    assert_eq!(
        decide(&state),
        vec![public_start(
            small(),
            boat_small(),
            StartReason::OverflowWaitElapsed {
                waited: Duration::from_secs(30)
            }
        )]
    );
}

#[test]
fn boat_only_retires_an_idle_public_runner_on_an_own_machine() {
    let mut state = public_snapshot();
    state.machines[0].runners = vec![public_runner("public-idle")];
    assert_eq!(
        decide(&state),
        vec![Action::StopRunner {
            runner_id: RunnerId("public-idle".into()),
            reason: StopReason::DestinationDisabled,
        }]
    );
}

#[test]
fn warm_runners_never_target_the_public_pool() {
    let mut state = snapshot();
    state.labels[0]
        .targets
        .insert(0, public_target("a", "ciproxy"));
    state.public_on_machines = vec![OrganizationId("a".into())];
    state.machines[0].warm_count = 1;
    state.machines[0].warm_allocation = vec![OrganizationId("a".into())];
    state.machines[0].runners = vec![public_runner("public-idle")];
    assert_eq!(
        decide(&state),
        vec![
            Action::StopRunner {
                runner_id: RunnerId("public-idle".into()),
                reason: StopReason::NoWaitingJob,
            },
            start("a", "ciproxy", small(), machine(), StartReason::WarmPool),
        ]
    );
}
