# SPDX-License-Identifier: Apache-2.0
"""Select the inputs and kernel name of a Linux image release."""

import os
from pathlib import Path


DEFINITION = Path(__file__).resolve().parent


def image_architecture():
    arch = os.environ.get("IMAGE_ARCH") or "x64"
    if arch not in ("x64", "arm64"):
        raise SystemExit(f"Unsupported IMAGE_ARCH {arch}. Use x64 or arm64.")
    return arch


def pin_suffix(arch):
    return "-arm64" if arch == "arm64" else ""


def kernel_file(arch):
    return "Image" if arch == "arm64" else "vmlinux"


def input_pins(arch):
    pins = {}
    paths = [DEFINITION / "pins.env"]
    if arch == "arm64":
        paths.append(DEFINITION / "pins-arm64.env")
    for path in paths:
        pins.update(line.split("=", 1) for line in path.read_text().splitlines()
                    if line and not line.startswith("#"))
    return pins
