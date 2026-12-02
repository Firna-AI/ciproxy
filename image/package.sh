#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail

definition=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=architecture.sh
source "$definition/architecture.sh"
artifacts=$(realpath "${1:?Usage: image/package.sh ARTIFACT_DIR}")
cd "$artifacts"
contents=(rootfs.ext4 "$kernel_file" upstream-software.json software-report.json
          measurement.json manifest.json)
sha256sum "${contents[@]}" > firecracker-content.sha256
tar --sparse -I 'zstd -T0' -cf "$archive_file" "${contents[@]}" firecracker-content.sha256
python3 - "$archive_key" "$archive_file" <<'PY'
import hashlib, json, pathlib, sys
key, filename = sys.argv[1:]
path = pathlib.Path(filename)
checksum = hashlib.sha256()
with path.open("rb") as source:
    for block in iter(lambda: source.read(1024 * 1024), b""):
        checksum.update(block)
downloads = {key: {"file": path.name, "sha256": checksum.hexdigest(),
                   "size_bytes": path.stat().st_size}}
pathlib.Path("downloads.json").write_text(json.dumps(downloads, indent=2) + "\n")
PY
sha256sum "${contents[@]}" "$archive_file" firecracker-content.sha256 downloads.json > SHA256SUMS
