"""Versions that must agree (decision record 0015).

* The tool that builds a Worker is the version of the `worker` crate, and
  the tool that makes its JavaScript side is the version of the
  `wasm-bindgen` crate: the pair is only tested together.
* The local runtime is exactly one version: the manifest names it exactly
  and the lock file has it.
"""

from __future__ import annotations

import json
import re
import tomllib
from pathlib import Path

from .common import ROOT

# The pinned tool, and the crate whose version in Cargo.lock it must have.
PAIRS = {"worker-build": "worker", "wasm-bindgen-cli": "wasm-bindgen"}
EXACT = re.compile(r"^\d+\.\d+\.\d+$")
# One version as the package manager of the runtime writes it: no range,
# and a pre-release named in full.
EXACT_PACKAGE = re.compile(r"^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$")


def problems(root: Path = ROOT) -> list[str]:
    found: list[str] = []
    with (root / "tools" / "versions.toml").open("rb") as file:
        tools = tomllib.load(file)["cargo"]
    with (root / "Cargo.lock").open("rb") as file:
        locked: dict[str, set[str]] = {}
        for package in tomllib.load(file)["package"]:
            locked.setdefault(package["name"], set()).add(package["version"])
    for tool, crate in PAIRS.items():
        pinned = tools.get(tool, {}).get("version")
        if locked.get(crate) != {pinned}:
            found.append(
                f"tools/versions.toml: {tool} is {pinned}, and Cargo.lock has {crate} "
                f"{sorted(locked.get(crate, []))}; they must be the same version"
            )
    for tool, table in tools.items():
        if not EXACT.match(str(table.get("version", ""))):
            found.append(f"tools/versions.toml: {tool} needs one exact version")

    manifest = json.loads((root / "package.json").read_text(encoding="utf-8"))
    lock = json.loads((root / "package-lock.json").read_text(encoding="utf-8"))
    if manifest.get("dependencies"):
        found.append("package.json: the local runtime is a development dependency")
    for name, wanted in manifest.get("devDependencies", {}).items():
        installed = lock.get("packages", {}).get(f"node_modules/{name}", {}).get("version")
        if not EXACT_PACKAGE.match(wanted) or installed != wanted:
            found.append(f"package.json: {name} must be one exact version that the lock file has ({wanted} / {installed})")
    return found
