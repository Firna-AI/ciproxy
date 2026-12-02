//! Dashboard capacity uses the same prepared bytes as hosted root admission.

use ciproxy_agent::root_sizing::{RootFit, RootRule, RootSizing};
use ciproxy_api::capacity::{Capacity, MachineCapacity};
use ciproxy_protocol::platform::Platform;
use ciproxy_protocol::resources::Slots;
use ciproxy_store_interface::gateway::MachineSnapshot;

pub(crate) struct ReportedCapacity;

impl MachineCapacity for ReportedCapacity {
    fn capacity(&self, snapshot: &MachineSnapshot) -> Capacity {
        match &snapshot.report {
            Some(report) => Capacity {
                slots: report.report.capacity,
                // A Mac has no Docker disks, as docker-disks.md says, so it
                // leases no bytes and sends no Docker report.
                job_disk_bytes: match snapshot.machine.platform {
                    Platform::MacosArm64 => Some(report.report.job_disk_bytes),
                    Platform::LinuxX64 | Platform::LinuxArm64 => report
                        .report
                        .docker_disks
                        .as_ref()
                        .measured()
                        .map(|docker| {
                            report
                                .report
                                .job_disk_bytes
                                .saturating_sub(docker.leased_bytes)
                        }),
                },
                image_disk_bytes: report
                    .report
                    .images
                    .selected()
                    .map(|image| image.root_disk_bytes),
            },
            None => Capacity {
                slots: Slots(0),
                job_disk_bytes: None,
                image_disk_bytes: None,
            },
        }
    }

    fn required_root(&self, snapshot: &MachineSnapshot, requested: u64) -> RootFit {
        let Some(image) = snapshot
            .report
            .as_ref()
            .and_then(|report| report.report.images.selected())
        else {
            return RootFit::Unknown;
        };
        RootRule::for_platform(
            snapshot.machine.platform,
            Some(image),
            RootSizing::for_image(image),
        )
        .fit(requested)
    }
}

#[cfg(test)]
#[path = "_tests_/capacity_tests.rs"]
mod capacity_tests;
