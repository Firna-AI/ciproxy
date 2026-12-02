//! Placement that depends on the selected macOS image and the APFS volume.

use ciproxy_protocol::resources::GIGABYTE;

use super::{decide, mac, mac_start, queued, with_mac_label};

/// A Mac with 30 GB of job disk: its VM is an APFS clone that holds the
/// label disk and a margin (24 GB), not the 100 GB image disk.
#[test]
fn a_mac_with_little_job_disk_runs_a_macos_job() {
    let mut state = with_mac_label();
    let mut machine = mac("mac");
    machine.disk_budget_bytes = 30 * GIGABYTE;
    state.machines = vec![machine];
    state.queue = vec![queued("a", "macos", 100)];

    assert_eq!(decide(&state), vec![mac_start("mac")]);
}

/// A clone cannot give the guest more than the free space of the fixed
/// image disk, so a label that asks for more does not fit the Mac.
#[test]
fn a_macos_label_above_the_free_space_of_the_image_waits() {
    let mut state = with_mac_label();
    state.labels.last_mut().unwrap().size.disk_bytes = 30 * GIGABYTE;
    state.machines = vec![mac("mac")];
    state.queue = vec![queued("a", "macos", 100)];

    assert_eq!(decide(&state), vec![]);
}

/// An older agent reports no free bytes of its image, so its Mac gets no
/// new job until it does.
#[test]
fn a_mac_with_no_measured_image_free_bytes_gets_no_new_job() {
    let mut state = with_mac_label();
    let mut machine = mac("mac");
    machine.selected_image.as_mut().unwrap().free_job_bytes = None;
    state.machines = vec![machine];
    state.queue = vec![queued("a", "macos", 100)];

    assert_eq!(decide(&state), vec![]);
}

/// The agent refuses a VM that the real free space of its volume cannot
/// hold, so placement passes over a Mac whose running clones filled it.
#[test]
fn a_full_mac_passes_the_job_to_a_mac_with_real_free_space() {
    let mut state = with_mac_label();
    let mut full = mac("full");
    full.free_bytes = Some(20 * GIGABYTE);
    let mut roomy = mac("roomy");
    roomy.free_bytes = Some(60 * GIGABYTE);
    state.machines = vec![full, roomy];
    state.queue = vec![queued("a", "macos", 100), queued("a", "macos", 99)];

    assert_eq!(
        decide(&state),
        vec![mac_start("roomy"), mac_start("roomy")],
        "60 GB holds two VMs of 24 GB, and 20 GB holds none"
    );
}

/// One pass counts its own starts against the real free space: 47 GB holds
/// one VM of 24 GB, not two, also when slots and the job disk hold two.
#[test]
fn one_pass_keeps_its_starts_within_the_real_free_space() {
    let mut state = with_mac_label();
    let mut machine = mac("mac");
    machine.free_bytes = Some(47 * GIGABYTE);
    state.machines = vec![machine];
    state.queue = vec![queued("a", "macos", 100), queued("a", "macos", 99)];

    assert_eq!(decide(&state), vec![mac_start("mac")]);
}
