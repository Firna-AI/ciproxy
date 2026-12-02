//! Label size and platform validation.

use ciproxy_protocol::platform::Platform;
use uuid::Uuid;

use crate::error::Error;
use crate::vm_size::VmSize;

use super::{CheckedLabel, Label, WhenNothingFits};

#[test]
fn invalid_label_settings_return_invalid_value() {
    let cases = [
        ("zero vCPU", 0, 1, 1, false, WhenNothingFits::Wait),
        ("zero memory", 1, 0, 1, false, WhenNothingFits::Wait),
        ("zero disk", 1, 1, 0, false, WhenNothingFits::Wait),
        ("macOS with Boat", 1, 1, 1, true, WhenNothingFits::Wait),
        (
            "macOS with LargestBoat",
            1,
            1,
            1,
            false,
            WhenNothingFits::LargestBoat,
        ),
    ];
    for (case, vcpus, memory_gb, disk_gb, allow_boat, when_nothing_fits) in cases {
        let result = CheckedLabel::new(Label {
            size: VmSize {
                vcpus,
                memory_gb,
                disk_gb,
            },
            allow_boat,
            when_nothing_fits,
            ..valid_label()
        });
        assert!(
            matches!(result, Err(Error::InvalidValue)),
            "{case}: expected InvalidValue, got {result:?}"
        );
    }
}

#[test]
fn valid_label_keeps_its_fields() {
    let expected = valid_label();
    let result = CheckedLabel::new(expected.clone()).map(CheckedLabel::into_label);
    assert_eq!(result.ok(), Some(expected));
}

fn valid_label() -> Label {
    Label {
        id: Uuid::from_u128(57),
        name: "ciproxy-macos-small".to_owned(),
        platform: Platform::MacosArm64,
        size: VmSize {
            vcpus: 1,
            memory_gb: 1,
            disk_gb: 1,
        },
        allow_machines: true,
        allow_boat: false,
        when_nothing_fits: WhenNothingFits::Wait,
    }
}
