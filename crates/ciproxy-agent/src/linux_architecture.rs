//! Linux architecture choices shared by the host, job images, and releases.

use ciproxy_protocol::platform::Platform;

/// The architectures that can host Linux job VMs.
#[derive(Clone, Copy)]
pub(crate) enum LinuxArchitecture {
    /// 64-bit x86.
    X64,
    /// 64-bit Arm.
    Arm64,
}

#[cfg(test)]
#[path = "_tests_/linux_architecture_tests.rs"]
mod linux_architecture_tests;

impl LinuxArchitecture {
    /// The architecture selected by the Linux build target.
    pub(crate) const NATIVE: Self = if cfg!(target_arch = "aarch64") {
        Self::Arm64
    } else {
        Self::X64
    };

    /// The host check rejects other Linux architectures before using the adapters.
    pub(crate) const SUPPORTED: bool = cfg!(any(target_arch = "x86_64", target_arch = "aarch64"));

    /// The platform reported to the control plane.
    pub(crate) const fn platform(self) -> Platform {
        match self {
            Self::X64 => Platform::LinuxX64,
            Self::Arm64 => Platform::LinuxArm64,
        }
    }

    /// The target of the agent and cache sidecar archives.
    pub(crate) const fn release_target(self) -> &'static str {
        match self {
            Self::X64 => "x86_64-unknown-linux-gnu",
            Self::Arm64 => "aarch64-unknown-linux-gnu",
        }
    }

    /// The kernel file in the Linux image and in the Firecracker jail.
    pub(crate) const fn kernel_file(self) -> &'static str {
        match self {
            Self::X64 => "vmlinux",
            Self::Arm64 => "Image",
        }
    }
}
