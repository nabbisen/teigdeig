"""The version of the workspace, and the changelog (decision record 0017).

* A version is three whole numbers, `MAJOR.MINOR.PATCH`, and nothing
  behind them but `-dev` (the trunk on its way to that version) or `-rc.N`
  (a candidate that is tried somewhere).
* **The first number is the owner's.** It stays at the value below until
  the owner has decided, explicitly and by name, to release another major
  version, and a decision record quotes that decision. Changing the
  constant is how that decision enters the tools: it is never changed for
  any other reason, and never together with other work.
* Every crate takes its version from the workspace.
* The changelog has `Unreleased` first, then one section for each release,
  the newest first, each with its day. The version of the workspace
  without its suffix is either the newest release, or newer than every
  release.
* **A migration that was released is never edited** (requirement Q-ENG-7):
  a schema changes by a new file. Each released migration is listed below
  with the release that froze it and the digest that it had then. A new
  migration is added to the list in the release commit of its release.
"""

from __future__ import annotations

import hashlib
import re
import tomllib
from pathlib import Path

from .common import ROOT

# The major version that the owner has decided. See the docstring.
OWNER_DECIDED_MAJOR = 0

# Released migrations: the file, the release that froze it, its SHA-256.
RELEASED_MIGRATIONS = {
    "migrations/registry/0001_registry.sql": (
        "0.1.0",
        "0007ac527c3dd44ddb33391e6209da0629b89cddbd43f63adbec7f0d28ead224",
    ),
    "migrations/tenant-data/0001_content.sql": (
        "0.1.0",
        "62100f954350183d000dd3d38b1ab2a08c0a9c8acb56bfd7057c3bf1ce3b0f0f",
    ),
}

VERSION = re.compile(r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(-dev|-rc\.[1-9]\d*)?$")
SECTION = re.compile(r"^## (.+)$", re.MULTILINE)
RELEASED = re.compile(r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*) — \d{4}-\d{2}-\d{2}$")


def problems(root: Path = ROOT, released: dict[str, tuple[str, str]] | None = None) -> list[str]:
    found: list[str] = []
    for name, (version_of, digest) in (RELEASED_MIGRATIONS if released is None else released).items():
        path = root / name
        if not path.is_file():
            found.append(f"{name}: the migration was released with {version_of} and is gone; a released migration stays")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            found.append(
                f"{name}: the migration was released with {version_of} and has changed; "
                "a schema changes by a new migration, never by editing a released one"
            )
    with (root / "Cargo.toml").open("rb") as file:
        manifest = tomllib.load(file)
    version = str(manifest.get("workspace", {}).get("package", {}).get("version", ""))
    match = VERSION.match(version)
    if not match:
        found.append(
            f"Cargo.toml: the version of the workspace is {version!r}; a version is three numbers, "
            "MAJOR.MINOR.PATCH, with nothing behind them but -dev or -rc.N"
        )
    elif int(match.group(1)) != OWNER_DECIDED_MAJOR:
        found.append(
            f"Cargo.toml: the version {version} is of series {match.group(1)}; a major version is the owner's "
            f"explicit decision, and the decided one is {OWNER_DECIDED_MAJOR} (decision record 0017)"
        )

    for manifest_path in sorted(root.glob("*/*/Cargo.toml")):
        if manifest_path.parts[-3] not in ("crates", "workers"):
            continue
        with manifest_path.open("rb") as file:
            package = tomllib.load(file).get("package", {})
        if package.get("version") != {"workspace": True}:
            name = manifest_path.relative_to(root).as_posix()
            found.append(f"{name}: a crate takes its version from the workspace (version.workspace = true)")

    changelog = (root / "CHANGELOG.md").read_text(encoding="utf-8")
    sections = SECTION.findall(changelog)
    unreleased_first = sections[:1] == ["Unreleased"]
    if not unreleased_first:
        found.append("CHANGELOG.md: the first section is “Unreleased”")
    releases: list[tuple[int, int, int]] = []
    for title in sections[1:] if unreleased_first else sections:
        released = RELEASED.match(title)
        if not released:
            found.append(
                f"CHANGELOG.md: the section “{title}” is not a release; a release is written "
                "“MAJOR.MINOR.PATCH — YYYY-MM-DD”, without a letter in front"
            )
            continue
        releases.append((int(released.group(1)), int(released.group(2)), int(released.group(3))))
    if releases != sorted(releases, reverse=True) or len(set(releases)) != len(releases):
        found.append("CHANGELOG.md: the releases stand newest first, each once; versions are compared as numbers")
    if match and releases:
        current = (int(match.group(1)), int(match.group(2)), int(match.group(3)))
        newest = releases[0]
        shown = ".".join(str(part) for part in newest)
        if match.group(4):
            if current <= newest:
                found.append(
                    f"Cargo.toml: the version {version} is on its way to a version that is not newer "
                    f"than the newest release in the changelog, {shown}"
                )
        elif current != newest:
            found.append(
                f"Cargo.toml: the version {version} has no suffix, so it is a release, "
                f"and the newest release in the changelog is {shown}"
            )
    return found
