# SPDX-License-Identifier: Apache-2.0
"""Exercise the renderer and bootstrap with an arm64 upstream fixture."""

import json
import pathlib
import re
import shlex
import subprocess

from _checks_.recipe_fixture import create_upstream
from _checks_.release_tools import command, record, tools_fixture
from pin_recipe import PINNED_RECIPE_DIRECTORY


def check_arm64_recipe(workspace):
    definition = pathlib.Path(__file__).resolve().parents[1]
    workspace.mkdir(parents=True, exist_ok=True)
    root, tools, events, environment = tools_fixture(workspace)
    upstream = create_upstream(root, "arm64")
    templates = upstream / "images/ubuntu/templates"
    templates.mkdir()
    (templates / "variable.ubuntu.pkr.hcl").touch()
    (templates / "build.ubuntu-24_04-arm64.pkr.hcl").write_text('''build {
  sources = ["source.azure-arm.image"]
  name = "ubuntu-24_04-arm64"
  provisioner "file" {
    source = "${path.root}/../toolsets/toolset-2404-arm64.json"
    destination = "/imagegeneration/installers/toolset.json"
  }
  provisioner "shell" {
    execute_command = "sudo sh -c '{{ .Vars }} {{ .Path }}'"
    inline          = ["sleep 30", "/usr/sbin/waagent -force -deprovision+user && export HISTSIZE=0 && sync"]
  }
}
''')
    environment["IMAGE_ARCH"] = "arm64"
    result = subprocess.run(["python3", str(definition / "prepare-template.py"),
                             str(upstream), str(root / "packer")],
                            env=environment, capture_output=True, text=True)
    assert result.returncode == 0, result.stderr
    recipe = (root / "packer/build.pkr.hcl").read_text()
    assert 'sources = ["source.qemu.arm64"]' in recipe
    toolset_path = "images/ubuntu/toolsets/toolset-2404-arm64.json"
    assert "../toolsets/toolset-2404-arm64.json" in recipe
    assert 'source = "${var.work_dir}/Image"' in recipe
    assert "sudo env IMAGE_ARCH=arm64 bash /tmp/ciproxy-image/provision.sh" in recipe
    assert "waagent -force -deprovision" not in recipe
    pinned = root / PINNED_RECIPE_DIRECTORY
    toolset = json.loads((pinned / toolset_path).read_text())
    pypy = next(tool for tool in toolset["toolcache"] if tool["name"] == "PyPy")
    assert pypy["versions"] == []
    assert toolset["docker"]["plugins"] == [
        {"plugin": "buildx", "version": "0.38.1", "asset": "linux-arm64"}]
    rust = (pinned / "images/ubuntu/scripts/build/install-rust.sh").read_text()
    assert "1.29.2/aarch64-unknown-linux-gnu/rustup-init" in rust

    bootstrap = re.search(r'provisioner "shell"\s*\{\s*inline\s*=\s*', recipe)
    commands, _ = json.JSONDecoder().raw_decode(recipe[bootstrap.end():])
    for name in ["cloud-init", "apt-get"]:
        command(tools, name, record())
    (tools / "sudo").write_text('#!/bin/sh\nexec "$@"\n')
    (tools / "sudo").chmod(0o755)
    sources = root / "ubuntu.sources"
    ports = "Types: deb\nURIs: http://ports.ubuntu.com/ubuntu-ports/\nSuites: noble\n"
    sources.write_text(ports)
    script = "\n".join(line.replace("/etc/apt/sources.list.d/ubuntu.sources", shlex.quote(str(sources)))
                       for line in commands)
    result = subprocess.run(["bash", "-e", "-c", script], env=environment, capture_output=True, text=True)
    assert result.returncode == 0, result.stderr
    assert sources.read_text() == ports
    assert [json.loads(line) for line in events.read_text().splitlines()] == [
        ["status", "--wait"], ["update"], ["install", "-y", "walinuxagent", "grub2-common"]]

    events.unlink()
    command(tools, "docker", record())
    script = (pinned / "images/ubuntu/scripts/build/install-docker.sh").read_text()
    cache = "\n".join(line for line in script.splitlines() if line.startswith(("docker pull", "    docker tag")))
    result = subprocess.run(["bash", "-e", "-c", cache], env=environment, capture_output=True, text=True)
    assert result.returncode == 0, result.stderr
    pull, tag = [json.loads(line) for line in events.read_text().splitlines()]
    assert pull[:2] == ["pull", "--platform=linux/amd64"]
    assert re.fullmatch(r"ghcr\.io/dependabot/dependabot-updater-core@sha256:[0-9a-f]{64}", pull[2])
    assert tag == ["tag", pull[2], "ghcr.io/dependabot/dependabot-updater-core:latest"]
