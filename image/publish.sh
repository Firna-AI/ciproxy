#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail

definition=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=architecture.sh
source "$definition/architecture.sh"
artifacts=$(realpath "${1:?Usage: image/publish.sh ARTIFACT_DIR gs://BUCKET/PREFIX}")
destination=${2:?Cloud Storage release prefix required}
generation_options=()
if [[ ${3:-} == --new-release ]]; then
    generation_options+=(--if-generation-match=0)
fi
(
    cd "$artifacts"
    sha256sum --check SHA256SUMS
)
gcloud storage cp "${generation_options[@]}" \
    "$artifacts/rootfs.ext4" \
    "$artifacts/$kernel_file" "$artifacts/upstream-software.json" \
    "$artifacts/software-report.json" \
    "$artifacts/$archive_file" "$artifacts/firecracker-content.sha256" \
    "$artifacts/downloads.json" \
    "$artifacts/manifest.json" "$artifacts/measurement.json" \
    "$artifacts/SHA256SUMS" "$destination/"
