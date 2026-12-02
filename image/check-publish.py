#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Check the Linux image publisher with a local fake Cloud Storage bucket."""

from pathlib import Path
import subprocess
import sys
import unittest

sys.dont_write_bytecode = True

from _checks_.publish_fixture import (
    ARCHIVE, BUCKET, IMAGE_ID, IMAGE_ROOT, NEW_ARCHIVE, PublishFixture, write_metadata,
)


PUBLISH = Path(__file__).resolve().with_name("publish.sh")


class Publish(PublishFixture):
    def publish(self, *options, release="new-release", **environment):
        return subprocess.run(
            ["bash", str(PUBLISH), str(self.artifacts), f"{IMAGE_ROOT}/{release}", *options],
            capture_output=True, text=True, env={**self.env, **environment},
        )

    def assert_published(self, result, release="new-release"):
        self.assertEqual(result.returncode, 0, result.stderr)
        folder = self.image_root / release
        self.assertEqual((folder / ARCHIVE).read_bytes(), NEW_ARCHIVE)
        self.assertEqual((folder / "manifest.json").read_bytes(),
                         (self.artifacts / "manifest.json").read_bytes())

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

    def test_refuses_a_nested_release_with_a_conflict_in_a_sibling_folder(self):
        write_metadata(self.image_root / "r1", IMAGE_ID, b"earlier archive")
        result = self.publish(release="linux/new-release", CIPROXY_IMAGE_ROOT=IMAGE_ROOT)
        self.assert_refused(result)
        self.assertIn(f"{IMAGE_ROOT}/r1", result.stderr)

    def test_refuses_against_an_earlier_release_in_a_nested_folder(self):
        write_metadata(self.image_root / "linux" / "old-release", IMAGE_ID, b"earlier archive")
        self.assert_refused(self.publish())

    def test_refuses_a_destination_outside_the_image_root(self):
        result = self.publish(CIPROXY_IMAGE_ROOT=f"gs://{BUCKET}/other")
        self.assert_refused(result)
        self.assertIn("is not under the image root", result.stderr)

    def test_failed_data_upload_leaves_no_manifest_and_allows_fresh_retry(self):
        result = self.publish("--new-release", release="partial", FIXTURE_FAIL_UPLOAD="downloads.json")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("Could not upload downloads.json", result.stderr)
        partial = self.image_root / "partial"
        self.assertEqual((partial / ARCHIVE).read_bytes(), NEW_ARCHIVE)
        self.assertFalse((partial / "manifest.json").exists())

        self.assert_published(self.publish("--new-release", release="retry"), release="retry")

    def test_new_release_uploads_manifest_last_with_generation_preconditions(self):
        self.assert_published(self.publish("--new-release"))
        uploads = self.uploads()
        self.assertEqual(len(uploads), 2)
        data, manifest = uploads
        destination = f"{IMAGE_ROOT}/new-release/"
        self.assertEqual(data[0], "--if-generation-match=0")
        self.assertCountEqual(data[1:-1], [
            str(artifact) for artifact in self.artifacts.iterdir() if artifact.name != "manifest.json"
        ])
        self.assertEqual(data[-1], destination)
        self.assertEqual(manifest, [
            "--if-generation-match=0", str(self.artifacts / "manifest.json"), destination,
        ])


if __name__ == "__main__":
    unittest.main(verbosity=2)
