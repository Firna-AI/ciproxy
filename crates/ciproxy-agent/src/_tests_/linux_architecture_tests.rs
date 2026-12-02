//! The agent and cache sidecar both request the GNU release for their host.

use super::LinuxArchitecture;

#[test]
fn linux_releases_use_the_target_of_the_host_architecture() {
    assert_eq!(
        LinuxArchitecture::X64.release_target(),
        "x86_64-unknown-linux-gnu"
    );
    assert_eq!(
        LinuxArchitecture::Arm64.release_target(),
        "aarch64-unknown-linux-gnu"
    );
}
