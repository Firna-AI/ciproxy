#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail

definition=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
artifacts=$(realpath "${1:?Usage: image/publish.sh ARTIFACT_DIR gs://BUCKET/PREFIX}")
destination=${2:?Cloud Storage release prefix required}
destination=${destination%/}
generation_options=()
if [[ ${3:-} == --new-release ]]; then
    generation_options+=(--if-generation-match=0)
fi
(
    cd "$artifacts"
    sha256sum --check SHA256SUMS
)
# CIPROXY_IMAGE_ROOT names the folder that holds every release. Without it,
# the parent folder of the destination is the image root.
image_root=${CIPROXY_IMAGE_ROOT:-${destination%/*}}
image_root=${image_root%/}
if [[ $destination != "$image_root"/* ]]; then
    echo "The destination $destination is not under the image root $image_root." >&2
    exit 1
fi
python3 -I "$definition/publish_release_check.py" "$artifacts" "$image_root"
gcloud storage cp "${generation_options[@]}" \
    "$artifacts/rootfs.ext4" \
    "$artifacts/vmlinux" "$artifacts/upstream-software.json" \
    "$artifacts/software-report.json" \
    "$artifacts/firecracker.tar.zst" "$artifacts/firecracker-content.sha256" \
    "$artifacts/downloads.json" "$artifacts/measurement.json" \
    "$artifacts/SHA256SUMS" "$destination/"
gcloud storage cp "${generation_options[@]}" "$artifacts/manifest.json" "$destination/"
