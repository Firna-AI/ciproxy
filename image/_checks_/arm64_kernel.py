# SPDX-License-Identifier: Apache-2.0
"""Exercise the arm64 kernel producer on a fixed cross-build host."""

import json
import os
import pathlib
import subprocess
import tempfile


def check_arm64_kernel(workspace):
    image = pathlib.Path(__file__).resolve().parents[1]
    workspace.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="arm64-kernel-", dir=workspace) as directory:
        work = pathlib.Path(directory).resolve()
        kernel = work / "linux-6.18.60"
        kernel.mkdir()
        (work / "kernel.config").write_text("fixture config\n")
        scripts = {
            "uname": "#!/bin/sh\nprintf 'x86_64\\n'\n",
            "make": '''#!/usr/bin/env python3
import json, pathlib, sys
pathlib.Path("make-calls").open("a").write(json.dumps(sys.argv[1:]) + "\\n")
target = sys.argv[-1]
if target in ("Image", "vmlinux"):
    output = pathlib.Path(sys.argv[2]) / ("arch/arm64/boot/Image" if target == "Image" else target)
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_bytes(b"kernel fixture")
''',
        }
        for name, script in scripts.items():
            path = work / name
            path.write_text(script)
            path.chmod(0o755)
        environment = {**os.environ, "IMAGE_ARCH": "arm64", "BUILD_CPUS": "2",
                       "CROSS_COMPILE": "", "PATH": f'{work}{os.pathsep}{os.environ["PATH"]}'}
        result = subprocess.run(["bash", str(image / "build-kernel.sh"), str(work)],
                                cwd=work, env=environment, capture_output=True, text=True)
        assert result.returncode == 0, result.stderr
        calls = [json.loads(line) for line in (work / "make-calls").read_text().splitlines()]
        make = ["-C", str(kernel), "ARCH=arm64", "CROSS_COMPILE=aarch64-linux-gnu-"]
        assert calls == [make + ["olddefconfig"], make + ["-j", "2", "Image"]], calls
        assert (work / "Image").read_bytes() == b"kernel fixture"
