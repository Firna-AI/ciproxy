#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Check the Linux image publisher with a local fake Cloud Storage bucket."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


PUBLISH = Path(__file__).resolve().with_name("publish.sh")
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
    for name in files:
        shutil.copyfile(name, destination / Path(name).name)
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


class Publish(unittest.TestCase):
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
        self.buckets = self.root / "buckets"
        self.image_root = self.buckets / BUCKET / "images"
        self.image_root.mkdir(parents=True)
        self.log = self.root / "gcloud.log"
        self.log.touch()
        gcloud = self.root / "gcloud"
        gcloud.write_text(f"#!{sys.executable} -I\n{FAKE_GCLOUD}")
        gcloud.chmod(0o755)
        self.env = {"PATH": f"{self.root}{os.pathsep}{os.environ['PATH']}", "LC_ALL": "C",
                    "TZ": "UTC", "FIXTURE_BUCKETS": str(self.buckets),
                    "FIXTURE_GCLOUD_LOG": str(self.log)}

    def publish(self, *options, release="new-release", **environment):
        return subprocess.run(
            ["bash", str(PUBLISH), str(self.artifacts), f"{IMAGE_ROOT}/{release}", *options],
            capture_output=True, text=True, env={**self.env, **environment},
        )

    def uploads(self):
        calls = [json.loads(line) for line in self.log.read_text().splitlines()]
        return [call[2:] for call in calls if call[:2] == ["storage", "cp"]]

    def assert_published(self, result):
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((self.image_root / "new-release" / ARCHIVE).read_bytes(), NEW_ARCHIVE)

    def assert_refused(self, result):
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertEqual(self.uploads(), [])

    def test_publishes_into_an_empty_image_root(self):
        self.assert_published(self.publish())

    def test_publishes_a_new_id_without_reading_other_downloads(self):
        write_metadata(self.image_root / "old-release", "other-image-id", None)
        result = self.publish()
        self.assert_published(result)
        self.assertEqual(result.stderr, "")

    def test_refuses_the_same_id_with_a_different_archive(self):
        write_metadata(self.image_root / "same-archive", IMAGE_ID, NEW_ARCHIVE)
        write_metadata(self.image_root / "z-conflicting-release", IMAGE_ID, b"earlier archive")
        result = self.publish()
        self.assert_refused(result)
        self.assertIn(f"{IMAGE_ROOT}/z-conflicting-release", result.stderr)
        self.assertIn("Set a new IMAGE_ID in image/pins.env and rebuild.", result.stderr)

    def test_warns_and_publishes_the_same_id_with_the_same_archive(self):
        write_metadata(self.image_root / "old-release", IMAGE_ID, NEW_ARCHIVE)
        result = self.publish()
        self.assert_published(result)
        self.assertIn("Warning:", result.stderr)
        self.assertIn(f"{IMAGE_ROOT}/old-release", result.stderr)

    def test_refuses_a_matching_release_without_download_metadata(self):
        write_metadata(self.image_root / "old-release", IMAGE_ID, None)
        result = self.publish()
        self.assert_refused(result)
        self.assertIn(f"Could not read {IMAGE_ROOT}/old-release/downloads.json", result.stderr)

    def test_refuses_when_listing_fails(self):
        error = "ERROR: (gcloud.storage.ls) HTTPError 403: Forbidden"
        result = self.publish(FIXTURE_LIST_ERROR=error)
        self.assert_refused(result)
        self.assertIn(f"Could not list {IMAGE_ROOT}/**/manifest.json", result.stderr)
        self.assertIn(error, result.stderr)

    def test_refuses_a_nested_release_against_an_earlier_release_of_the_image_root(self):
        write_metadata(self.image_root / "linux" / "old-release", IMAGE_ID, b"earlier archive")
        result = self.publish(release="linux/new-release", CIPROXY_IMAGE_ROOT=IMAGE_ROOT)
        self.assert_refused(result)
        self.assertIn(f"{IMAGE_ROOT}/linux/old-release", result.stderr)

    def test_refuses_against_an_earlier_release_in_a_nested_folder(self):
        write_metadata(self.image_root / "linux" / "old-release", IMAGE_ID, b"earlier archive")
        self.assert_refused(self.publish())

    def test_refuses_a_destination_outside_the_image_root(self):
        result = self.publish(CIPROXY_IMAGE_ROOT=f"gs://{BUCKET}/other")
        self.assert_refused(result)
        self.assertIn("is not under the image root", result.stderr)

    def test_new_release_upload_keeps_the_generation_precondition(self):
        self.assert_published(self.publish("--new-release"))
        upload, = self.uploads()
        self.assertEqual(upload[0], "--if-generation-match=0")


if __name__ == "__main__":
    unittest.main(verbosity=2)
