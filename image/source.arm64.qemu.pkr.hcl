# SPDX-License-Identifier: Apache-2.0
variable "efi_firmware_code" { default = "/usr/share/AAVMF/AAVMF_CODE.fd" }
variable "efi_firmware_vars" { default = "/usr/share/AAVMF/AAVMF_VARS.fd" }

source "qemu" "arm64" {
  qemu_binary          = "qemu-system-aarch64"
  machine_type         = "virt"
  accelerator          = "kvm"
  cpu_model            = "host"
  efi_boot             = true
  efi_firmware_code    = var.efi_firmware_code
  efi_firmware_vars    = var.efi_firmware_vars
  efi_drop_efivars     = true
  disk_image           = true
  iso_url              = "${var.work_dir}/ubuntu.qcow2"
  iso_checksum         = "file:${var.work_dir}/ubuntu.sha256"
  output_directory     = "${var.work_dir}/qemu-output"
  vm_name              = "ciproxy.qcow2"
  format               = "qcow2"
  disk_size            = "80G"
  disk_interface       = "virtio-scsi"
  net_device           = "virtio-net-pci"
  cpus                 = var.build_cpus
  memory               = var.build_memory_mb
  headless             = true
  cd_files             = ["${var.work_dir}/seed/user-data", "${var.work_dir}/seed/meta-data"]
  cd_label             = "cidata"
  cdrom_interface      = "virtio-scsi"
  ssh_username         = "packer"
  ssh_private_key_file = "${var.work_dir}/build-key"
  ssh_timeout          = "30m"
  shutdown_command     = "sudo /sbin/poweroff"
  shutdown_timeout     = "10m"
}
