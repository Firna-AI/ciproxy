# SPDX-License-Identifier: Apache-2.0
"""Check a Linux image ID against every release under the image root."""

import json
from pathlib import Path
import re
import subprocess
import sys


def storage(action, url):
    return subprocess.run(["gcloud", "storage", action, url], capture_output=True, text=True)


def existing_manifests(image_root):
    pattern = f"{image_root}/**/manifest.json"
    result = storage("ls", pattern)
    if result.returncode == 0:
        return result.stdout.strip().splitlines()
    error = result.stderr.strip()
    message = error.removeprefix("ERROR: (gcloud.storage.ls) ")
    if not result.stdout.strip() and message.rstrip(".") in (
        "One or more URLs matched no objects", "No objects match",
    ):
        return []
    detail = error or f"gcloud exited with status {result.returncode}."
    raise ValueError(f"Could not list {pattern}. {detail}")


def read_field(location, *keys):
    try:
        if isinstance(location, Path):
            contents = location.read_bytes()
        else:
            result = storage("cat", location)
            if result.returncode:
                raise ValueError(result.stderr.strip() or f"gcloud exited with status {result.returncode}.")
            contents = result.stdout
        value = json.loads(contents)
        for key in keys:
            value = value[key]
        if not isinstance(value, str) or not value.strip():
            raise ValueError("expected a nonempty string")
    except (KeyError, OSError, TypeError, ValueError) as error:
        field = ".".join(keys)
        raise ValueError(f"Could not read {location} for {field}. {error}") from error
    return value


def archive_sha256(location):
    sha256 = read_field(location, "firecracker", "sha256").lower()
    if not re.fullmatch(r"[0-9a-f]{64}", sha256):
        raise ValueError(f"Could not read {location}. Expected a Firecracker archive SHA-256.")
    return sha256


def check_release(artifacts, image_root):
    if not image_root.startswith("gs://") or not image_root[5:].split("/", 1)[0]:
        raise ValueError("Use a Cloud Storage release folder such as gs://BUCKET/images/RELEASE.")
    image_id = read_field(artifacts / "manifest.json", "image_id")
    sha256 = archive_sha256(artifacts / "downloads.json")
    for manifest in existing_manifests(image_root):
        if read_field(manifest, "image_id") != image_id:
            continue
        folder = manifest.rsplit("/", 1)[0]
        if archive_sha256(f"{folder}/downloads.json") != sha256:
            raise ValueError(
                f"Refusing to publish image ID {image_id}. {folder} uses it with a different archive SHA-256. "
                "Set a new IMAGE_ID in image/pins.env and rebuild."
            )
        print(f"Warning: {folder} already has image ID {image_id} and the same archive SHA-256.",
              file=sys.stderr)


if __name__ == "__main__":
    try:
        check_release(Path(sys.argv[1]), sys.argv[2])
    except (OSError, ValueError) as error:
        sys.exit(str(error))
