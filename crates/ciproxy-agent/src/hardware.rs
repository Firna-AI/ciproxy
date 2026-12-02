//! Linux hardware observations. Missing KVM produces zero slots, not rejection.

use std::sync::Arc;

use ciproxy_protocol::platform::Virtualization;
use ciproxy_protocol::reports::{DiskReport, HardwareReport};

use crate::area::AreaFiles;
use crate::boundaries::Host;
use crate::error::{Error, ErrorResultExt, Result};
use crate::host_paths::CONTROL;
use crate::host_system::HostSystem;
use crate::linux_architecture::LinuxArchitecture;

pub(crate) struct LinuxHost {
    pub(crate) system: Arc<dyn HostSystem>,
    pub(crate) area: Arc<dyn AreaFiles>,
    pub(crate) architecture: LinuxArchitecture,
}

impl Host for LinuxHost {
    fn require_root(&self) -> Result<()> {
        let bytes = self.system.read("/proc/self/status")?;
        let status = String::from_utf8_lossy(&bytes);
        let root = status
            .lines()
            .find(|line| line.starts_with("Uid:"))
            .and_then(|line| line.split_whitespace().nth(2))
            == Some("0");
        if !root || !LinuxArchitecture::SUPPORTED {
            return Err(Error::HostUnsupported);
        }
        Ok(())
    }

    fn hostname(&self) -> Result<String> {
        Ok(
            String::from_utf8(self.system.read("/proc/sys/kernel/hostname")?)
                .context("read host name")?
                .trim()
                .to_owned(),
        )
    }

    fn hardware(&self) -> Result<HardwareReport> {
        let cpuinfo =
            String::from_utf8(self.system.read("/proc/cpuinfo")?).context("read processor")?;
        let meminfo =
            String::from_utf8(self.system.read("/proc/meminfo")?).context("read memory")?;
        let memory_kib = meminfo
            .lines()
            .find(|line| line.starts_with("MemTotal:"))
            .and_then(|line| line.split_whitespace().nth(1))
            .unwrap_or("0")
            .parse::<u64>()
            .context("parse total memory")?;
        let threads = cpuinfo
            .lines()
            .filter_map(cpu_entry)
            .filter(|(key, _)| *key == "processor")
            .count() as u32;
        let disk = self.area.inspect()?;
        let capacity = disk.record.as_ref().map_or(disk.host_bytes, |record| {
            disk.host_bytes.min(record.source_capacity)
        });
        Ok(HardwareReport {
            platform: self.architecture.platform(),
            processor: processor_name(&cpuinfo, self.architecture),
            threads,
            memory_bytes: memory_kib.saturating_mul(1024),
            virtualization: if self.system.kvm() {
                Virtualization::Available
            } else {
                Virtualization::KvmUnavailable
            },
            disks: vec![DiskReport {
                name: CONTROL.to_owned(),
                capacity_bytes: capacity,
                free_bytes: disk
                    .free_bytes
                    .min(disk.area_free.unwrap_or(0))
                    .min(capacity),
            }],
        })
    }
}

fn processor_name(cpuinfo: &str, architecture: LinuxArchitecture) -> String {
    let name = match architecture {
        LinuxArchitecture::X64 => cpu_field(cpuinfo, "model name").map(str::to_owned),
        LinuxArchitecture::Arm64 => cpuinfo.split("\n\n").find_map(arm_core_name),
    };
    name.unwrap_or_else(|| "Unknown processor".to_owned())
}

fn cpu_entry(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.split_once(':')?;
    Some((key.trim(), value.trim()))
}

fn cpu_field<'a>(cpuinfo: &'a str, name: &str) -> Option<&'a str> {
    cpuinfo
        .lines()
        .filter_map(cpu_entry)
        .find_map(|(key, value)| (key == name).then_some(value))
}

fn arm_core_name(core: &str) -> Option<String> {
    let hex_field = |name| u16::from_str_radix(cpu_field(core, name)?.strip_prefix("0x")?, 16).ok();
    let implementer = hex_field("CPU implementer")?;
    let part = hex_field("CPU part")?;
    let designer = match implementer {
        0x41 => "Arm",
        0x42 => "Broadcom",
        0x43 => "Cavium",
        0x46 => "Fujitsu",
        0x48 => "HiSilicon",
        0x4e => "NVIDIA",
        0x51 => "Qualcomm",
        0x53 => "Samsung",
        0x56 => "Marvell",
        0x61 => "Apple",
        0x6d => "Microsoft",
        0x70 => "Phytium",
        0xc0 => "Ampere",
        _ => return Some(format!("Arm64 CPU {implementer:#04x}, part {part:#05x}")),
    };
    let core = match (implementer, part) {
        (0x41, 0xd03) => "Cortex-A53",
        (0x41, 0xd05) => "Cortex-A55",
        (0x41, 0xd07) => "Cortex-A57",
        (0x41, 0xd08) => "Cortex-A72",
        (0x41, 0xd09) => "Cortex-A73",
        (0x41, 0xd0a) => "Cortex-A75",
        (0x41, 0xd0b) => "Cortex-A76",
        (0x41, 0xd0c) => "Neoverse-N1",
        (0x41, 0xd0d) => "Cortex-A77",
        (0x41, 0xd40) => "Neoverse-V1",
        (0x41, 0xd41) => "Cortex-A78",
        (0x41, 0xd49) => "Neoverse-N2",
        (0x41, 0xd4f) => "Neoverse-V2",
        (0x41, 0xd84) => "Neoverse-V3",
        (0x61, 0x000) => "virtual CPU",
        _ => return Some(format!("{designer} CPU part {part:#05x}")),
    };
    Some(format!("{designer} {core}"))
}

#[cfg(test)]
#[path = "_tests_/host_capacity_tests.rs"]
mod host_capacity_tests;
