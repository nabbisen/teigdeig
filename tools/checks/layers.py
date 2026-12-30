"""The direction of dependencies (decision record 0013).

Every crate of the workspace has a list of the crates that it depends on,
and the list is here. A dependency that is not on the list is refused, and
so is a list that names a dependency which is gone: adding a dependency is
a decision that somebody makes and somebody reviews, not a side effect.

What the lists say:

* the domain core depends on no other crate of the workspace and on no
  runtime: it is plain values and rules;
* only the Workers, and the adapters that the studio shares with the probe,
  depend on the runtime of the platform;
* only the test kit depends on a database engine;
* the public Worker reaches neither the use cases nor the interface of the
  studio nor the adapters, which can write, directly or through another
  crate: what it does not link, it cannot run;
* no part of the product depends on what exists for tests: the test kit,
  the contracts of the ports, the probe.
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

from .common import ROOT

EXPECTED: dict[str, dict[str, set[str]]] = {
    "teigdeig-core": {"normal": {"serde", "serde_json", "sha2"}, "dev": set()},
    "teigdeig-delivery": {"normal": {"teigdeig-core"}, "dev": set()},
    "teigdeig-app": {"normal": {"serde", "serde_json", "teigdeig-core"}, "dev": set()},
    "teigdeig-api": {"normal": {"serde", "serde_json", "teigdeig-app", "teigdeig-core"}, "dev": set()},
    "teigdeig-port-contracts": {"normal": {"teigdeig-app", "teigdeig-core"}, "dev": set()},
    "teigdeig-testkit": {
        "normal": {"rusqlite", "teigdeig-app", "teigdeig-core", "teigdeig-delivery", "teigdeig-port-contracts"},
        "dev": {"serde_json", "teigdeig-api"},
    },
    "teigdeig-worker-adapters": {"normal": {"teigdeig-app", "teigdeig-core", "worker"}, "dev": set()},
    "teigdeig-worker-delivery": {"normal": {"teigdeig-core", "teigdeig-delivery", "worker"}, "dev": set()},
    "teigdeig-worker-probe": {
        "normal": {
            "serde_json",
            "teigdeig-app",
            "teigdeig-core",
            "teigdeig-port-contracts",
            "teigdeig-worker-adapters",
            "worker",
        },
        "dev": set(),
    },
    "teigdeig-worker-studio": {
        "normal": {"teigdeig-api", "teigdeig-app", "teigdeig-core", "teigdeig-worker-adapters", "worker"},
        "dev": set(),
    },
}

PUBLIC_WORKER = "teigdeig-worker-delivery"
# What the public Worker must not reach, however indirectly.
NOT_PUBLIC = {"teigdeig-app", "teigdeig-api", "teigdeig-worker-adapters", "teigdeig-testkit", "rusqlite"}

# What exists for tests, and the only crates that may depend on it.
FOR_TESTS = {
    "teigdeig-testkit": set(),
    "teigdeig-port-contracts": {"teigdeig-testkit", "teigdeig-worker-probe"},
    "teigdeig-worker-probe": set(),
}


def problems(root: Path = ROOT) -> list[str]:
    metadata = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if metadata.returncode != 0:
        return [f"cargo metadata failed: {metadata.stderr.strip()[:300]}"]
    return judge({package["name"]: package for package in json.loads(metadata.stdout)["packages"]})


def judge(packages: dict[str, dict]) -> list[str]:
    """What is wrong with the crates of a workspace, given what
    `cargo metadata` says about each of them."""
    found: list[str] = []
    for name in sorted(set(packages) | set(EXPECTED)):
        if name not in EXPECTED:
            found.append(f"{name}: the crate has no list of dependencies in tools/checks/layers.py")
            continue
        if name not in packages:
            found.append(f"{name}: the crate is listed in tools/checks/layers.py and does not exist")
            continue
        actual: dict[str, set[str]] = {"normal": set(), "dev": set(), "build": set()}
        for dependency in packages[name]["dependencies"]:
            actual[dependency["kind"] or "normal"].add(dependency["name"])
        if actual["build"]:
            found.append(f"{name}: build dependencies are not expected: {sorted(actual['build'])}")
        for kind in ("normal", "dev"):
            expected = EXPECTED[name][kind]
            for extra in sorted(actual[kind] - expected):
                found.append(f"{name}: depends on {extra} ({kind}), which its list does not allow")
            for gone in sorted(expected - actual[kind]):
                found.append(f"{name}: its list names {gone} ({kind}), which it does not depend on")

    # What the public Worker reaches through the crates of the workspace.
    reached, queue = set(), [PUBLIC_WORKER]
    while queue:
        name = queue.pop()
        for dependency in packages.get(name, {}).get("dependencies", []):
            if dependency["kind"] is None and dependency["name"] not in reached:
                reached.add(dependency["name"])
                queue.append(dependency["name"])
    for name in sorted(reached & NOT_PUBLIC):
        found.append(f"{PUBLIC_WORKER}: the public Worker reaches {name}")

    # The lists above say this already, crate by crate. It is said once
    # more as the rule that it is, so that a list which is changed to allow
    # it is still refused.
    for name in sorted(packages):
        for dependency in packages[name].get("dependencies", []):
            wanted = dependency["name"]
            if wanted in FOR_TESTS and name not in FOR_TESTS[wanted]:
                found.append(f"{name}: depends on {wanted}, which exists for tests and is no part of the product")
    return found
