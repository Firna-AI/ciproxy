//! Explicit host budgets and the documented history window change routing.

use ciproxy_agent::root_sizing::RootSizing;
use ciproxy_protocol::identifiers::{ImageId, OrganizationId};
use ciproxy_protocol::platform::Platform;
use ciproxy_protocol::statistics::Statistics;
use ciproxy_scaler::actions::{Action, StartReason};
use ciproxy_scaler::decision::decide;

use crate::snapshot::build;

use super::fixtures::{at, input, job, organization};

#[test]
fn routing_requires_recent_contact_and_a_selected_image() {
    let mut input = input();
    let runnable = vec![input.organizations[0].id];
    let original = input.machines[0].clone();
    for (name, age_seconds, image_id, connected) in [
        ("ready", Some(59), Some("fixture"), true),
        ("missing image", Some(0), None, false),
        (
            "unknown selected image",
            Some(0),
            Some("missing-image"),
            false,
        ),
        ("no contact", None, Some("fixture"), false),
        ("exact boundary", Some(60), Some("fixture"), false),
        ("stale contact", Some(61), Some("fixture"), false),
    ] {
        let machine = &mut input.machines[0];
        *machine = original.clone();
        machine.machine.last_contact_at =
            age_seconds.map(|seconds| at() - chrono::Duration::seconds(seconds));
        machine.report.as_mut().unwrap().report.images.newest =
            image_id.map(|id| ImageId(id.to_owned()));
        let snapshot = build(&input, &runnable, at(), RootSizing::default());
        assert_eq!(snapshot.machines[0].connected, connected, "{name}");
        let warm_starts = decide(&snapshot)
            .iter()
            .filter(|action| matches!(action, Action::StartRunner(start) if start.reason == StartReason::WarmPool))
            .count();
        assert_eq!(warm_starts, usize::from(connected), "{name}");
    }
    input.machines[0] = original;
    input.machines[0].report = None;
    let snapshot = build(&input, &runnable, at(), RootSizing::default());
    assert!(!snapshot.machines[0].connected, "no report");
    assert_eq!(decide(&snapshot), vec![], "no report");
}

#[test]
fn persisted_image_budget_still_limits_warm_starts_when_cache_reporting_fails() {
    let mut input = input();
    input.machines[0].report.as_mut().unwrap().report.cache = Statistics::Unavailable;
    let runnable = input
        .organizations
        .iter()
        .map(|organization| organization.id)
        .collect::<Vec<_>>();
    let actions =
        ciproxy_scaler::decision::decide(&build(&input, &runnable, at(), RootSizing::default()));
    assert_eq!(actions.iter().filter(|action|matches!(action,Action::StartRunner(start) if start.reason==StartReason::WarmPool)).count(),1);
}

#[test]
fn docker_statistics_keep_gross_disk_separate_and_block_starts_until_measured() {
    let mut input = input();
    let runnable = vec![input.organizations[0].id];
    let measured_empty = input.machines[0]
        .report
        .as_ref()
        .unwrap()
        .report
        .docker_disks
        .clone();
    input.machines[0]
        .report
        .as_mut()
        .unwrap()
        .report
        .docker_disks
        .as_mut()
        .measured()
        .unwrap()
        .leased_bytes = 10_000_000_000;
    let snapshot = build(&input, &runnable, at(), RootSizing::default());
    assert_eq!(snapshot.machines[0].disk_budget_bytes, 150_000_000_000);
    assert_eq!(
        snapshot.machines[0].docker_leased_bytes,
        Some(10_000_000_000)
    );
    assert_eq!(decide(&snapshot), vec![]);

    input.machines[0]
        .report
        .as_mut()
        .unwrap()
        .report
        .docker_disks = Statistics::Unavailable;
    let snapshot = build(&input, &runnable, at(), RootSizing::default());
    assert_eq!(snapshot.machines[0].docker_leased_bytes, None);
    assert_eq!(decide(&snapshot), vec![]);

    input.machines[0]
        .report
        .as_mut()
        .unwrap()
        .report
        .docker_disks = measured_empty;
    let snapshot = build(&input, &runnable, at(), RootSizing::default());
    assert_eq!(snapshot.machines[0].docker_leased_bytes, Some(0));
    let reasons: Vec<_> = decide(&snapshot)
        .into_iter()
        .map(|action| match action {
            Action::StartRunner(start) => Some(start.reason),
            _ => None,
        })
        .collect();
    assert_eq!(reasons, vec![Some(StartReason::WarmPool)]);
}

#[test]
fn warm_history_uses_only_default_label_jobs_in_the_last_day() {
    for (platform, label) in [
        (Platform::LinuxX64, "ciproxy"),
        (Platform::LinuxArm64, "ciproxy-arm64"),
    ] {
        assert_default_label_history(platform, label);
    }
}

fn assert_default_label_history(platform: Platform, label: &str) {
    let mut input = input();
    input.organizations.push(organization(6));
    input.machines[0].machine.platform = platform;
    input.labels[0].platform = platform;
    input.labels[0].name = label.to_owned();
    input.machines[0]
        .report
        .as_mut()
        .unwrap()
        .report
        .job_disk_bytes = 600_000_000_000;
    input.jobs = vec![
        job(10, 2, 25),
        job(11, 2, 25),
        job(12, 2, 25),
        job(13, 6, 1),
    ];
    let runnable = input
        .organizations
        .iter()
        .map(|organization| organization.id)
        .collect::<Vec<_>>();
    let actions =
        ciproxy_scaler::decision::decide(&build(&input, &runnable, at(), RootSizing::default()));
    let starts = actions
        .into_iter()
        .filter_map(|action| match action {
            Action::StartRunner(start) => Some(start.organization_id),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        starts,
        vec![
            OrganizationId(input.organizations[1].id.to_string()),
            OrganizationId(input.organizations[1].id.to_string())
        ],
        "{platform:?}"
    );
}

#[test]
fn older_selected_local_image_keeps_its_own_root_allocation_during_a_new_release_download() {
    let mut input = input();
    input.machines[0]
        .report
        .as_mut()
        .unwrap()
        .report
        .images
        .available[0]
        .root_disk_bytes = 1_000_000_000;
    let runnable = input
        .organizations
        .iter()
        .map(|organization| organization.id)
        .collect::<Vec<_>>();
    let snapshot = build(
        &input,
        &runnable,
        at(),
        RootSizing {
            image_root_bytes: 10_000_000_000,
        },
    );
    let starts: Vec<_> = ciproxy_scaler::decision::decide(&snapshot)
        .into_iter()
        .filter_map(|action| match action {
            Action::StartRunner(start) => Some(start),
            _ => None,
        })
        .collect();
    assert_eq!(starts.len(), 1);
    assert_eq!(starts[0].requested_size.disk_bytes, 80_000_000_000);
    assert_eq!(starts[0].size.disk_bytes, 83_491_524_608);
    let policy = crate::docker_budget::policy(&input, input.machines[0].machine.id).unwrap();
    assert_eq!(policy.image.root_disk_bytes, 1_000_000_000);
    assert_eq!(policy.spare_bytes, 0);
}
