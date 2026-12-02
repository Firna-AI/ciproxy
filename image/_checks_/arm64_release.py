# SPDX-License-Identifier: Apache-2.0
"""Check the arm64 release layout with a local uploader fixture."""

import hashlib
import json
import os
import pathlib
import shutil

from _checks_.export_fixture import create, run


def check_arm64_release(workspace):
    image = pathlib.Path(__file__).resolve().parents[1]
    root, source, work, environment = create(workspace, image)
    print("Fixture evidence: " + str(root), flush=True)
    environment["IMAGE_ARCH"] = "arm64"
    kernel = "raw arm64 kernel fixture\n"
    (work / "Image").write_text(kernel)
    (source / "var/lib/dpkg/status").write_text(
        "Package: libgbm-dev\nStatus: install ok installed\nVersion: 1.0-fixture\n")
    run([shutil.which("chroot"), str(source), "/usr/bin/bash", "/image/provision.sh"], root,
        "arm64-provision", {**os.environ, "PATH": "/usr/bin", "IMAGE_ARCH": "arm64"})
    assert (source / "kernel-install-observation").read_text().splitlines() == [
        "/tmp/Image-ciproxy", "/boot/Image-ciproxy"]
    run(["bash", str(image / "export.sh"), str(work)], root, "arm64-export", environment)

    artifacts = work / "artifacts"
    manifest = json.loads((artifacts / "manifest.json").read_text())
    assert manifest["image_id"] == (source / "etc/ciproxy/image-id").read_text().strip()
    assert manifest["image_id"].startswith("ubuntu24-arm64-")
    assert manifest["inputs"]["RUNNER_URL"].split("/")[-1].startswith("actions-runner-linux-arm64-")
    assert manifest["root_disk_bytes"] == (artifacts / "rootfs.ext4").stat().st_size
    measurement = json.loads((artifacts / "measurement.json").read_text())
    assert set(measurement["artifacts"]) == {"Image", "rootfs.ext4"}
    differences = measurement["apt_pin_differences"]
    assert differences["difference_count"] == 1, differences
    assert differences["differences"][0]["package"] == "libgbm-dev", differences

    archive = artifacts / "firecracker-arm64.tar.zst"
    downloads = json.loads((artifacts / "downloads.json").read_text())
    assert downloads == {"firecracker_arm64": {
        "file": archive.name, "sha256": hashlib.sha256(archive.read_bytes()).hexdigest(),
        "size_bytes": archive.stat().st_size,
    }}
    tar_args = ["tar", "-I", "zstd"]
    names = run([*tar_args, "-tf", str(archive)], root, "arm64-members").splitlines()
    assert set(names) == {"Image", "rootfs.ext4", "upstream-software.json", "software-report.json",
                          "measurement.json", "manifest.json", "firecracker-content.sha256"}
    assert run([*tar_args, "-xOf", str(archive), "Image"], root, "arm64-image") == kernel

    gcloud = root / "tools/gcloud"
    gcloud.write_text('#!/bin/sh\nprintf "%s\\n" "$@"\n')
    gcloud.chmod(0o755)
    destination = "gs://fixture-images/" + manifest["image_id"]
    output = run(["bash", str(image / "publish.sh"), str(artifacts), destination, "--new-release"],
                 root, "arm64-publish", environment)
    assert output.splitlines()[-14:] == [
        "storage", "cp", "--if-generation-match=0",
        *(str(artifacts / name) for name in (
            "rootfs.ext4", "Image", "upstream-software.json", "software-report.json",
            "firecracker-arm64.tar.zst", "firecracker-content.sha256", "downloads.json",
            "manifest.json", "measurement.json", "SHA256SUMS")),
        destination + "/",
    ]
