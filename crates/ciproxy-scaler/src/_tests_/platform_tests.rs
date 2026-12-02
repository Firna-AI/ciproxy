//! Job and warm runner placement by platform.

use ciproxy_agent::root_sizing::MACOS_ROOT_MARGIN_BYTES;
use ciproxy_protocol::identifiers::{ImageId, JobId, MachineId, OrganizationId, RunnerId};
use ciproxy_protocol::images::ImageMetadata;
use ciproxy_protocol::platform::Platform;
use ciproxy_protocol::resources::GIGABYTE;

use crate::actions::{Action, Destination, StartReason, StopReason};
use crate::decision::decide;
use crate::snapshot::{Machine, NothingFits, RunnerState, Snapshot};

use super::fixtures::{boat, label, queued, runner, small, snapshot, start};

mod macos_disk_tests;

fn mac(id: &str) -> Machine {
    let mut machine = snapshot().machines.remove(0);
    machine.id = MachineId(id.into());
    machine.platform = Platform::MacosArm64;
    machine.selected_image = Some(standard_macos_image());
    machine
}

fn with_mac_label() -> Snapshot {
    let mut state = snapshot();
    let mut mac_label = label("macos", small());
    mac_label.platform = Platform::MacosArm64;
    state.labels.push(mac_label);
    state
}

fn mac_start(machine: &str) -> Action {
    mac_runner_start(machine, "macos", StartReason::OwnMachineCapacity)
}

fn mac_runner_start(machine: &str, name: &str, reason: StartReason) -> Action {
    let mut action = start(
        "a",
        name,
        small(),
        Destination::Machine(MachineId(machine.into())),
        reason,
    );
    if let Action::StartRunner(start) = &mut action {
        start.platform = Platform::MacosArm64;
        // A macOS VM is an APFS clone: it holds its label disk and a margin.
        start.size.disk_bytes = start.requested_size.disk_bytes + MACOS_ROOT_MARGIN_BYTES;
    }
    action
}

fn arm64_start(label: &str, reason: StartReason) -> Action {
    let mut action = start(
        "a",
        label,
        small(),
        Destination::Machine(MachineId("arm64".into())),
        reason,
    );
    if let Action::StartRunner(start) = &mut action {
        start.platform = Platform::LinuxArm64;
    }
    action
}

fn arm64() -> Machine {
    let mut machine = snapshot().machines.remove(0);
    machine.platform = Platform::LinuxArm64;
    machine.id = MachineId("arm64".into());
    machine
}

#[test]
fn macos_jobs_run_only_on_macs() {
    let mut state = with_mac_label();
    state.machines.push(mac("mac"));
    state.queue = vec![queued("a", "macos", 100)];
    assert_eq!(decide(&state), vec![mac_start("mac")]);
}

#[test]
fn linux_jobs_never_run_on_macs() {
    let mut state = with_mac_label();
    state.machines = vec![mac("mac")];
    state.queue = vec![queued("a", "ciproxy", 100)];
    assert_eq!(
        decide(&state),
        vec![boat(
            "a",
            "ciproxy",
            small(),
            "small",
            StartReason::NoEligibleMachine,
        )]
    );
    state.labels[0].destinations.boat = false;
    assert_eq!(decide(&state), vec![]);
}

#[test]
fn macos_jobs_wait_for_a_mac_whatever_the_boat_switch_says() {
    let mut state = with_mac_label();
    state.labels[2].destinations.boat = true;
    state.labels[2].nothing_fits = NothingFits::LargestBoatSize;
    state.queue = vec![queued("a", "macos", 100)];
    assert_eq!(decide(&state), vec![], "a free Linux machine only");

    state.machines = vec![mac("busy")];
    state.machines[0].capacity.0 = 0;
    assert_eq!(decide(&state), vec![], "a full Mac only");
}

#[test]
fn arm64_jobs_wait_for_an_arm64_machine_whatever_the_boat_switch_says() {
    let mut state = snapshot();
    let mut arm_label = label("ciproxy-arm64", small());
    arm_label.platform = Platform::LinuxArm64;
    arm_label.nothing_fits = NothingFits::LargestBoatSize;
    arm_label.destinations.boat = false;
    state.labels.push(arm_label);
    state.machines.push(mac("mac"));
    state.queue = vec![queued("a", "ciproxy-arm64", 100)];
    assert_eq!(decide(&state), vec![], "only x64 and macOS machines");

    state.labels.last_mut().unwrap().destinations.boat = true;
    assert_eq!(decide(&state), vec![], "Boat cannot serve Linux arm64");

    let mut machine = arm64();
    machine.capacity.0 = 0;
    state.machines.push(machine);
    assert_eq!(decide(&state), vec![], "the arm64 machine is full");
    state.machines.last_mut().unwrap().capacity.0 = 1;
    assert_eq!(
        decide(&state),
        vec![arm64_start(
            "ciproxy-arm64",
            StartReason::OwnMachineCapacity
        )]
    );
}

#[test]
fn a_mac_runs_at_most_two_vms_whatever_its_slots() {
    let mut state = with_mac_label();
    state.machines = vec![mac("mac")];
    state.queue = vec![
        queued("a", "macos", 100),
        queued("a", "macos", 90),
        queued("a", "macos", 80),
    ];
    assert_eq!(decide(&state), vec![mac_start("mac"), mac_start("mac")]);

    let running = |id: &str| runner(id, "a", "macos", RunnerState::Running(JobId(id.into())));
    state.machines[0].runners = vec![running("first")];
    assert_eq!(decide(&state), vec![mac_start("mac")]);

    state.machines[0].runners.push(running("second"));
    assert_eq!(decide(&state), vec![]);
}

#[test]
fn macs_keep_warm_runners_of_ciproxy_macos_only() {
    let mut state = snapshot();
    let mut warm = label("ciproxy-macos", small());
    warm.platform = Platform::MacosArm64;
    state.labels.push(warm);
    let mut machine = mac("mac");
    machine.warm_count = 3;
    machine.warm_allocation = vec![OrganizationId("a".into()); 3];
    state.machines = vec![machine];
    let expected = mac_runner_start("mac", "ciproxy-macos", StartReason::WarmPool);
    assert_eq!(decide(&state), vec![expected.clone(), expected]);

    state.labels.pop();
    assert_eq!(decide(&state), vec![], "no ciproxy-macos label");
}

#[test]
fn retires_an_idle_x64_runner_named_like_the_arm64_warm_label() {
    let mut state = snapshot();
    state.labels.push(label("ciproxy-arm64", small()));
    let machine = &mut state.machines[0];
    machine.warm_count = 1;
    machine.warm_allocation = vec![OrganizationId("a".into())];
    machine.runners = vec![runner("custom", "a", "ciproxy-arm64", RunnerState::Ready)];

    assert_eq!(
        decide(&state),
        vec![
            Action::StopRunner {
                runner_id: RunnerId("custom".into()),
                reason: StopReason::NoWaitingJob,
            },
            start(
                "a",
                "ciproxy",
                small(),
                Destination::Machine(MachineId("machine".into())),
                StartReason::WarmPool,
            ),
        ],
    );
}

#[test]
fn arm64_machines_keep_warm_runners_of_ciproxy_arm64_only() {
    let mut state = snapshot();
    let mut warm = label("ciproxy-arm64", small());
    warm.platform = Platform::LinuxArm64;
    let mut custom = label("ciproxy-macos", small());
    custom.platform = Platform::LinuxArm64;
    state.labels.extend([custom, warm]);
    let mut machine = arm64();
    machine.warm_count = 1;
    machine.warm_allocation = vec![OrganizationId("a".into())];
    machine.runners = vec![runner("custom", "a", "ciproxy-macos", RunnerState::Ready)];
    state.machines = vec![machine];
    let stop = Action::StopRunner {
        runner_id: RunnerId("custom".into()),
        reason: StopReason::NoWaitingJob,
    };
    assert_eq!(
        decide(&state),
        vec![
            stop.clone(),
            arm64_start("ciproxy-arm64", StartReason::WarmPool)
        ]
    );
    state.labels.last_mut().unwrap().platform = Platform::LinuxX64;
    assert_eq!(decide(&state), vec![stop], "no arm64 warm label");
}

/// The standard macOS release: a 100 GB disk with 21.8 GB free for a job.
fn standard_macos_image() -> ImageMetadata {
    ImageMetadata {
        image_id: ImageId("macos-26.7.3-standard-v2".into()),
        root_disk_bytes: 100 * GIGABYTE,
        free_job_bytes: Some(21_800_000_000),
    }
}
