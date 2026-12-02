#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Keep every full-image provisioner and replace only Azure packaging."""

import argparse
import pathlib
import shutil

from image_architecture import image_architecture, kernel_file, pin_suffix
from pin_recipe import PINNED_RECIPE_DIRECTORY, render


def prepare_template(templates, output, arch="x64"):
    build_name = "ubuntu-24_04" + pin_suffix(arch)
    recipe = (templates / f"build.{build_name}.pkr.hcl").read_text()
    azure_source = 'sources = ["source.azure-arm.image"]'
    marker = f'  name = "{build_name}"'
    if azure_source not in recipe or marker not in recipe:
        raise RuntimeError("Pinned upstream Azure source or build name changed")
    qemu_source = "image" if arch == "x64" else "arm64"
    recipe = recipe.replace(azure_source, f'sources = ["source.qemu.{qemu_source}"]')
    recipe = recipe.replace("${path.root}", str(templates))
    azure_cleanup = '''  provisioner "shell" {
    execute_command = "sudo sh -c '{{ .Vars }} {{ .Path }}'"
    inline          = ["sleep 30", "/usr/sbin/waagent -force -deprovision+user && export HISTSIZE=0 && sync"]
  }
'''
    if azure_cleanup not in recipe:
        raise RuntimeError("Pinned upstream Azure packaging block changed")
    recipe = recipe.replace(azure_cleanup, "")
    bootstrap = '''
  provisioner "shell" {
    inline = [
      "sudo cloud-init status --wait",
      "sudo apt-get update",
      "sudo apt-get install -y walinuxagent grub2-common"'''
    # Upstream checks that x64 uses the mirror list and arm64 uses Ubuntu Ports.
    if arch == "x64":
        bootstrap += ''',
      "sudo sed -i -E 's|http://archive[.]ubuntu[.]com/ubuntu/?$|http://azure.archive.ubuntu.com/ubuntu/|' /etc/apt/sources.list.d/ubuntu.sources"'''
    bootstrap += "\n    ]\n  }\n"
    recipe = recipe.replace(marker, marker + "\n" + bootstrap)
    packaging = '''
  provisioner "file" {
    source = var.guest_binary
    destination = "/tmp/ciproxy-guest"
  }
  provisioner "shell" {
    inline = ["mkdir -p /tmp/ciproxy-image"]
  }
  provisioner "file" {
    source = var.cache_binary
    destination = "/tmp/ciproxy-cache-sidecar"
  }
  provisioner "file" {
    source = "${var.worker_overlay}/"
    destination = "/tmp/ciproxy-worker"
  }
  provisioner "file" {
    source = "${var.image_definition}/"
    destination = "/tmp/ciproxy-image"
  }
  provisioner "file" {
    source = "${var.work_dir}/runner.tar.gz"
    destination = "/tmp/ciproxy-runner.tar.gz"
  }
  provisioner "file" {
    source = "${var.work_dir}/@KERNEL@"
    destination = "/tmp/@KERNEL@-ciproxy"
  }
  provisioner "shell" {
    inline = ["sudo @ENV@bash /tmp/ciproxy-image/provision.sh"]
  }
'''
    environment = "env IMAGE_ARCH=arm64 " if arch == "arm64" else ""
    packaging = packaging.replace("@KERNEL@", kernel_file(arch)).replace("@ENV@", environment)
    recipe = recipe.rstrip().removesuffix("}") + packaging + "}\n"
    output.mkdir(parents=True, exist_ok=True)
    (output / "build.pkr.hcl").write_text(recipe)
    shutil.copy(templates / "variable.ubuntu.pkr.hcl", output)
    definition = pathlib.Path(__file__).parent
    shutil.copy(definition / "source.qemu.pkr.hcl", output)
    arm64_source = definition / "source.arm64.qemu.pkr.hcl"
    if arch == "arm64":
        shutil.copy(arm64_source, output)
    else:
        (output / arm64_source.name).unlink(missing_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("upstream", type=pathlib.Path)
    parser.add_argument("output", type=pathlib.Path)
    args = parser.parse_args()
    pinned = args.output.resolve().parent / PINNED_RECIPE_DIRECTORY
    arch = image_architecture()
    render(args.upstream.resolve(), pinned, arch)
    prepare_template(pinned / "images/ubuntu/templates", args.output, arch)


if __name__ == "__main__":
    main()
