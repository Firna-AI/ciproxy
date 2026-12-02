# SPDX-License-Identifier: Apache-2.0
"""Apply common exact software selections to the runner-images toolset."""

import json

from image_architecture import pin_suffix


def apply_toolset(upstream, pins, arch="x64"):
    path = upstream / f"images/ubuntu/toolsets/toolset-2404{pin_suffix(arch)}.json"
    toolset = json.loads(path.read_text())
    versions = pins["versions"]
    names = {"Python": "Python", "node": "Node.js", "go": "Go", "Ruby": "Ruby"}
    for tool in toolset["toolcache"]:
        if tool["name"] in names:
            tool["versions"] = versions[names[tool["name"]]]
            if "default" in tool:
                tool["default"] = tool["versions"][0]
        elif tool["name"] == "CodeQL" and arch == "x64":
            tool["versions"] = [versions["CodeQL Action Bundle"]]
        elif tool["name"] == "PyPy" and arch == "x64":
            tool["versions"] = [value.split(" ")[0] for value in versions["PyPy"]]
    toolset["java"]["maven"] = versions["Maven"]
    toolset["pwsh"]["version"] = versions["PowerShell"]
    toolset["vcpkg"] = {"commit": pins["extra"]["vcpkg_commit"]}
    for module in toolset["powershellModules"]:
        module["versions"] = versions[module["name"]]
    for component in toolset["docker"]["components"]:
        if component["package"] == "containerd.io":
            component["version"] = pins["extra"]["containerd"]
    for plugin in toolset["docker"]["plugins"]:
        if plugin["plugin"] == "buildx":
            plugin["version"] = versions["Docker-Buildx"]
    path.write_text(json.dumps(toolset, indent=2) + "\n")
