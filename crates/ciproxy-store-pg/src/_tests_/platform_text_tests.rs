//! Stored text for platforms.

use ciproxy_protocol::platform::Platform;

use super::platform_text;

#[test]
fn linux_arm64_uses_its_wire_value() {
    assert_eq!(platform_text(Platform::LinuxArm64), "linux_arm64");
}
