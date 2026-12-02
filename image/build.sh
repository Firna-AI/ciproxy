#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail

definition=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
repository=$(dirname "$definition")
# shellcheck source=architecture.sh
source "$definition/architecture.sh"
work_dir=${1:?Usage: image/build.sh WORK_DIR [prepare-only]}
mode=${2:-build}
if [[ $image_arch == arm64 && $mode != prepare-only ]]; then
    if [[ $(uname -s) != Linux || $(uname -m) != aarch64 || ! -r /dev/kvm || ! -w /dev/kvm ]]; then
        printf 'The full arm64 image build needs an arm64 Linux host with read and write access to /dev/kvm.\n' >&2
        exit 2
    fi
fi
mkdir -p "$work_dir"
work_dir=$(realpath "$work_dir")
export PACKER_PLUGIN_PATH="$work_dir/packer-plugins"
export PACKER_CACHE_DIR="$work_dir/packer-cache"

bash "$definition/fetch.sh" "$work_dir"
mkdir -p "$work_dir/seed"
if [[ ! -f "$work_dir/build-key" ]]; then
    ssh-keygen -q -t ed25519 -N '' -f "$work_dir/build-key"
fi
cat > "$work_dir/seed/user-data" <<EOF
#cloud-config
users:
  - name: packer
    groups: [sudo]
    sudo: ALL=(ALL) NOPASSWD:ALL
    shell: /bin/bash
    ssh_authorized_keys:
      - $(cat "$work_dir/build-key.pub")
EOF
printf 'instance-id: ciproxy-image-build\n' > "$work_dir/seed/meta-data"
printf '%s  ubuntu.qcow2\n' "$UBUNTU_SHA256" > "$work_dir/ubuntu.sha256"
python3 "$definition/prepare-template.py" \
    "$work_dir/runner-images-$RUNNER_IMAGES_COMMIT" "$work_dir/packer"
if [[ $mode == prepare-only ]]; then
    exit 0
fi

bash "$definition/build-kernel.sh" "$work_dir"
if [[ $image_arch == arm64 ]]; then
    target=aarch64-unknown-linux-gnu
    cargo zigbuild --manifest-path "$repository/Cargo.toml" --locked --release \
        --package ciproxy-guest --package ciproxy-cache-sidecar \
        --target "$target.2.17" --target-dir "$work_dir/cargo-target"
    binaries="$work_dir/cargo-target/$target/release"
else
    cargo build --manifest-path "$repository/Cargo.toml" --release --package ciproxy-guest --package ciproxy-cache-sidecar
    binaries="$repository/target/release"
fi
bash "$definition/build-runner.sh" "$work_dir"
python3 "$definition/runner-patch/worker-overlay.py" --worker-output "$work_dir/patched-worker$pin_suffix" \
    --runner-archive "$work_dir/runner.tar.gz" --output "$work_dir/worker-overlay"
packer init "$work_dir/packer"
packer build -only "ubuntu-24_04$pin_suffix.qemu.$packer_source" \
    -var "work_dir=$work_dir" \
    -var "guest_binary=$binaries/ciproxy-guest" \
    -var "cache_binary=$binaries/ciproxy-cache-sidecar" \
    -var "worker_overlay=$work_dir/worker-overlay" \
    -var "image_definition=$definition" \
    -var "image_os=ubuntu24$pin_suffix" -var "image_version=$PACKER_IMAGE_VERSION" \
    "$work_dir/packer"
bash "$definition/export.sh" "$work_dir"
