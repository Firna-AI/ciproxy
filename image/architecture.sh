# SPDX-License-Identifier: Apache-2.0
# Source this from a script that sets definition to the image directory.
# shellcheck disable=SC2034,SC2154

image_arch=${IMAGE_ARCH:-x64}
case $image_arch in
    x64)
        pin_suffix=
        kernel_file=vmlinux
        archive_key=firecracker
        archive_file=firecracker.tar.zst
        packer_source=image
        ;;
    arm64)
        pin_suffix=-arm64
        kernel_file=Image
        archive_key=firecracker_arm64
        archive_file=firecracker-arm64.tar.zst
        packer_source=arm64
        ;;
    *)
        printf 'Unsupported IMAGE_ARCH %s. Use x64 or arm64.\n' "$image_arch" >&2
        return 2
        ;;
esac
PACKER_IMAGE_VERSION=20261101.360.1
# shellcheck source=pins.env
source "$definition/pins.env"
if [[ $image_arch == arm64 ]]; then
    # shellcheck source=pins-arm64.env
    source "$definition/pins-arm64.env"
fi
