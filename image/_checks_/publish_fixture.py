# SPDX-License-Identifier: Apache-2.0
"""Provide a local Cloud Storage bucket for the Linux publisher checks."""

import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile
import unittest


IMAGE_ID = "linux-fixture-v1"
BUCKET = "fixture-bucket"
IMAGE_ROOT = f"gs://{BUCKET}/images"
ARCHIVE = "firecracker.tar.zst"
NEW_ARCHIVE = b"fixture archive"

FAKE_GCLOUD = r"""
import json
import os
from pathlib import Path
import shutil
import sys

arguments = sys.argv[1:]
with open(os.environ["FIXTURE_GCLOUD_LOG"], "a") as log:
    log.write(json.dumps(arguments) + "\n")
storage, action, *args = arguments
assert storage == "storage", arguments
root = Path(os.environ["FIXTURE_BUCKETS"])

def fail(message):
    print(message, file=sys.stderr)
    sys.exit(1)

if action == "ls":
    error = os.environ.get("FIXTURE_LIST_ERROR")
    if error:
        fail(error)
    pattern, = args
    matches = sorted(root.glob(pattern.removeprefix("gs://")))
    if not matches:
        fail("ERROR: (gcloud.storage.ls) One or more URLs matched no objects.")
    for match in matches:
        print(f"gs://{match.relative_to(root)}")
elif action == "cat":
    url, = args
    try:
        print((root / url.removeprefix("gs://")).read_text(), end="")
    except FileNotFoundError:
        fail(f"ERROR: (gcloud.storage.cat) Object not found: {url}")
elif action == "cp":
    if args[0] == "--if-generation-match=0":
        args = args[1:]
    *files, url = args
    destination = root / url.removeprefix("gs://")
    destination.mkdir(parents=True, exist_ok=True)
    fail_upload = os.environ.get("FIXTURE_FAIL_UPLOAD")
    failed = False
    # Other files can succeed when one file in a parallel upload fails.
    for source in map(Path, files):
        if source.name == fail_upload:
            failed = True
        else:
            shutil.copyfile(source, destination / source.name)
    if failed:
        fail(f"ERROR: (gcloud.storage.cp) Could not upload {fail_upload}")
else:
    fail(f"Unexpected gcloud call: {arguments}")
"""


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def write_metadata(folder, image_id, archive):
    folder.mkdir(parents=True)
    (folder / "manifest.json").write_text(json.dumps({"image_id": image_id}))
    if archive is None:
        return
    downloads = {"firecracker": {"file": ARCHIVE, "sha256": sha256(archive),
                                 "size_bytes": len(archive)}}
    (folder / "downloads.json").write_text(json.dumps(downloads))


class PublishFixture(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="ciproxy-publish-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.artifacts = self.root / "artifacts"
        write_metadata(self.artifacts, IMAGE_ID, NEW_ARCHIVE)
        for name in ("rootfs.ext4", "vmlinux", "upstream-software.json", "software-report.json",
                     "measurement.json", "firecracker-content.sha256"):
            (self.artifacts / name).write_text("fixture\n")
        (self.artifacts / ARCHIVE).write_bytes(NEW_ARCHIVE)
        checksums = "".join(f"{sha256(file.read_bytes())}  {file.name}\n"
                            for file in sorted(self.artifacts.iterdir()))
        (self.artifacts / "SHA256SUMS").write_text(checksums)
        buckets = self.root / "buckets"
        self.image_root = buckets / BUCKET / "images"
        self.image_root.mkdir(parents=True)
        self.log = self.root / "gcloud.log"
        self.log.touch()
        gcloud = self.root / "gcloud"
        gcloud.write_text(f"#!{sys.executable} -I\n{FAKE_GCLOUD}")
        gcloud.chmod(0o755)
        self.env = {"PATH": f"{self.root}{os.pathsep}{os.environ['PATH']}", "LC_ALL": "C",
                    "TZ": "UTC", "FIXTURE_BUCKETS": str(buckets),
                    "FIXTURE_GCLOUD_LOG": str(self.log)}

    def uploads(self):
        calls = [json.loads(line) for line in self.log.read_text().splitlines()]
        return [call[2:] for call in calls if call[:2] == ["storage", "cp"]]

    def assert_refused(self, result):
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertEqual(self.uploads(), [])
