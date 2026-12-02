"""Check image ID collisions through the deployment publish command."""

from pathlib import Path
import subprocess
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[4] / "image"))

from _checks_.publish_fixture import BUCKET, IMAGE_ID, IMAGE_ROOT, PublishFixture, write_metadata


PUBLISH = Path(__file__).resolve().parents[1] / "publish-job-image.py"


class PublishJobImageTests(PublishFixture):
    def test_refuses_a_nested_release_with_a_conflict_in_a_sibling_folder(self):
        write_metadata(self.image_root / "r1", IMAGE_ID, b"earlier archive")
        credentials = self.root / "publisher-credentials.json"
        credentials.write_text("{}\n")
        credentials.chmod(0o600)

        result = subprocess.run(
            [sys.executable, str(PUBLISH), str(self.artifacts), BUCKET, "linux/new-release"],
            env={**self.env, "CIPROXY_GCLOUD_CREDENTIALS_FILE": str(credentials)},
            capture_output=True, text=True,
        )

        self.assert_refused(result)
        self.assertIn(f"Refusing to publish image ID {IMAGE_ID}. {IMAGE_ROOT}/r1", result.stderr)
        self.assertNotIn("JOB_IMAGE_MANIFEST_PATH=", result.stdout)


if __name__ == "__main__":
    unittest.main(verbosity=2)
