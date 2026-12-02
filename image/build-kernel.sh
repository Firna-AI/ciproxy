#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail

definition=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=architecture.sh
source "$definition/architecture.sh"
work_dir=$(realpath "${1:?Usage: image/build-kernel.sh WORK_DIR}")
kernel_dir="$work_dir/linux-$KERNEL_VERSION"
kernel_path=$kernel_file
make_options=()
if [[ $image_arch == arm64 ]]; then
    cross_compile=${CROSS_COMPILE:-}
    if [[ $(uname -m) != aarch64 ]]; then
        cross_compile=${CROSS_COMPILE:-aarch64-linux-gnu-}
    fi
    make_options=(ARCH=arm64 "CROSS_COMPILE=$cross_compile")
    kernel_path="arch/arm64/boot/$kernel_file"
fi
if [[ -z ${SOURCE_DATE_EPOCH:-} ]]; then
    SOURCE_DATE_EPOCH=$(git -C "$definition" show -s --format=%ct HEAD 2>/dev/null || true)
fi
export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-0}
export KBUILD_BUILD_USER=builder
export KBUILD_BUILD_HOST=localhost
export KBUILD_BUILD_VERSION=1
KBUILD_BUILD_TIMESTAMP=$(LC_ALL=C date -u --date="@$SOURCE_DATE_EPOCH" '+%a %b %e %T UTC %Y')
export KBUILD_BUILD_TIMESTAMP
cp "$work_dir/kernel.config" "$kernel_dir/.config"
make -C "$kernel_dir" "${make_options[@]}" olddefconfig
make -C "$kernel_dir" "${make_options[@]}" -j "${BUILD_CPUS:-4}" "$kernel_file"
cp "$kernel_dir/$kernel_path" "$work_dir/$kernel_file"
sha256sum "$work_dir/$kernel_file"
