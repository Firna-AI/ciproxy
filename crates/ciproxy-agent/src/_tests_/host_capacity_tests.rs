//! The underlying disk is reported once. The mounted XFS size is not reserved twice.

use std::sync::Arc;

use unimock::{MockFn, Unimock, matching};

use crate::area::AreaFilesMock;
use crate::boundaries::Host;
use crate::capacity::machine_resources;
use crate::error::Error;
use crate::hardware::LinuxHost;
use crate::host_fixtures::inventory;
use crate::host_system::HostSystemMock;
use crate::linux_architecture::LinuxArchitecture;
use crate::storage_sizing::DEFAULT_IMAGE_BYTES;

#[test]
fn minimum_host_reports_raw_capacity_and_separate_job_disk_without_double_reserve() {
    for (kvm, host, physical_free, area_free, capacity, free, job_disk, slots) in [
        (
            true,
            250_000_000_000,
            65_000_000_000,
            Some(50_000_000_000),
            250_000_000_000,
            50_000_000_000,
            82_500_000_000,
            1,
        ),
        (
            true,
            500_000_000_000,
            150_000_000_000,
            Some(59_000_000_000),
            250_000_000_000,
            59_000_000_000,
            82_500_000_000,
            1,
        ),
        (
            true,
            250_000_000_000,
            20_000_000_000,
            Some(0),
            250_000_000_000,
            0,
            82_500_000_000,
            1,
        ),
        (
            false,
            250_000_000_000,
            5_000_000_000,
            Some(59_000_000_000),
            250_000_000_000,
            5_000_000_000,
            82_500_000_000,
            0,
        ),
        (
            true,
            200_000_000_000,
            35_000_000_000,
            Some(10_000_000_000),
            200_000_000_000,
            10_000_000_000,
            45_000_000_000,
            1,
        ),
        (
            true,
            250_000_000_000,
            65_000_000_000,
            None,
            250_000_000_000,
            0,
            82_500_000_000,
            1,
        ),
    ] {
        let mut current = inventory();
        current.host_bytes = host;
        current.free_bytes = physical_free;
        current.area_free = area_free;
        let mock = Arc::new(Unimock::new((
            HostSystemMock::read.some_call(matching!("/proc/cpuinfo"))
                .returns(Ok(b"processor\t: 0\nprocessor\t: 1\nprocessor\t: 2\nprocessor\t: 3\nmodel name: fixture\n".to_vec())),
            HostSystemMock::read.some_call(matching!("/proc/meminfo"))
                .returns(Ok(b"MemTotal: 16000000 kB\n".to_vec())),
            HostSystemMock::kvm.some_call(matching!()).returns(kvm),
            AreaFilesMock::inspect.some_call(matching!()).returns(Ok(current)),
        )));
        let hardware = LinuxHost {
            system: mock.clone(),
            area: mock.clone(),
            architecture: LinuxArchitecture::X64,
        }
        .hardware()
        .unwrap();
        assert_eq!(hardware.processor, "fixture");
        assert_eq!(hardware.threads, 4);
        assert_eq!(
            serde_json::to_value(hardware.platform).unwrap(),
            "linux_x64"
        );
        assert_eq!(hardware.disks[0].capacity_bytes, capacity);
        assert_eq!(hardware.disks[0].free_bytes, free);
        assert_eq!(
            machine_resources(&hardware, DEFAULT_IMAGE_BYTES).job_disk_bytes,
            job_disk
        );
        assert_eq!(
            machine_resources(&hardware, DEFAULT_IMAGE_BYTES).slots.0,
            slots
        );
    }
}

#[test]
fn linux_host_requires_an_effective_uid_of_zero() {
    for (status, root) in [
        ("Uid:\t1000\t0\t0\t0\n", true),
        ("Uid:\t0\t1000\t1000\t1000\n", false),
    ] {
        let mock = Arc::new(Unimock::new(
            HostSystemMock::read
                .some_call(matching!("/proc/self/status"))
                .returns(Ok(status.as_bytes().to_vec())),
        ));
        let host = LinuxHost {
            system: mock.clone(),
            area: mock,
            architecture: LinuxArchitecture::NATIVE,
        };
        let result = host.require_root();
        assert!(
            matches!(
                (root, result),
                (true, Ok(())) | (false, Err(Error::HostUnsupported))
            ),
            "{status}"
        );
    }
}

/// The Pi capture is from <https://github.com/NixOS/nixpkgs/issues/260754#issuecomment-2614122573>.
/// The Lima capture is from the Ubuntu arm64 VM on the Mac mini M4.
#[test]
fn arm64_hardware_reports_the_platform_designer_core_and_threads() {
    for (cpuinfo, name, threads) in [
        (
            include_str!("fixtures/raspberry-pi-5-cpuinfo.txt"),
            "Arm Cortex-A76",
            4,
        ),
        (
            include_str!("fixtures/lima-arm64-cpuinfo.txt"),
            "Apple virtual CPU",
            2,
        ),
        (
            "processor\t: 0\nCPU implementer\t: 0x41\nCPU part\t: 0xfff\n",
            "Arm CPU part 0xfff",
            1,
        ),
    ] {
        let mock = Arc::new(Unimock::new((
            HostSystemMock::read
                .some_call(matching!("/proc/cpuinfo"))
                .returns(Ok(cpuinfo.as_bytes().to_vec())),
            HostSystemMock::read
                .some_call(matching!("/proc/meminfo"))
                .returns(Ok(b"MemTotal: 16000000 kB\n".to_vec())),
            HostSystemMock::kvm.some_call(matching!()).returns(true),
            AreaFilesMock::inspect
                .some_call(matching!())
                .returns(Ok(inventory())),
        )));
        let report = LinuxHost {
            system: mock.clone(),
            area: mock,
            architecture: LinuxArchitecture::Arm64,
        }
        .hardware()
        .unwrap();
        assert_eq!(report.processor, name);
        assert_eq!(report.threads, threads, "{name}");
        assert_eq!(
            serde_json::to_value(report.platform).unwrap(),
            "linux_arm64"
        );
    }
}
