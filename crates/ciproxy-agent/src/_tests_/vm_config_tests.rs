//! Boot drives contain the disposable job root with a dormant slot for the checked Docker drive.

use crate::fixtures::vm;
use crate::linux_architecture::LinuxArchitecture;
use crate::vm_config::VmConfig;

#[test]
fn vm_boots_with_one_writable_root_and_a_dormant_docker_slot() {
    let config = serde_json::to_value(VmConfig::for_vm(
        &vm("runner", false),
        LinuxArchitecture::X64,
    ))
    .unwrap();
    assert_eq!(
        config["drives"],
        serde_json::json!([{
            "drive_id": "rootfs",
            "path_on_host": "/rootfs.ext4",
            "is_root_device": true,
            "is_read_only": false,
        }, {"drive_id":"docker","path_on_host":"/docker-slot","is_root_device":false,"is_read_only":false}])
    );
}

#[test]
fn each_linux_vm_uses_its_kernel_and_boot_arguments() {
    let record = vm("runner", false);
    for (architecture, kernel, args) in [
        (
            LinuxArchitecture::X64,
            "/vmlinux",
            "console=ttyS0 reboot=k panic=1 pci=off root=/dev/vda rw ip=172.30.0.2::172.30.0.1:255.255.255.252::eth0:off",
        ),
        (
            LinuxArchitecture::Arm64,
            "/Image",
            "console=ttyS0 reboot=k panic=1 root=/dev/vda rw ip=172.30.0.2::172.30.0.1:255.255.255.252::eth0:off",
        ),
    ] {
        let config = serde_json::to_value(VmConfig::for_vm(&record, architecture)).unwrap();
        assert_eq!(
            config["boot-source"],
            serde_json::json!({"kernel_image_path": kernel, "boot_args": args}),
            "{kernel}"
        );
    }
}
