"""Versions, the changelog, released migrations and schemas, and the
versions of the interfaces (decision record 0017).

Two constants in this file are **the owner's**, and are changed for no
other reason than a decision of the owner that a decision record quotes,
in a commit that does nothing else:

* `OWNER_DECIDED_MAJOR`: the major version of the product. A first major
  version is the owner's explicit decision, in words that name it.
* `PROMISED`: for each interface that others build on, the version that
  the owner has promised. 0 means provisional.

What the check holds:

* The version of the workspace is three whole numbers, `MAJOR.MINOR.PATCH`,
  with nothing behind them but `-dev` (the trunk on its way to that
  version). Its first number is the decided one. Every other manifest takes its version from the
  workspace.
* The changelog has `Unreleased` first, then one section for each release,
  the newest first, each once, each with a day that exists; nothing else
  in it is headed like a version.
* A version with a suffix is on its way to the release that follows the
  newest one: the next second number, or the next third. A version
  without a suffix is the newest release; then nothing stands under
  `Unreleased`, and every migration is in the list of released ones.
* **A migration that was released is never edited** (requirement Q-ENG-7).
  Each is listed with the release that froze it and its digest then.
* **A version of a schema that was released never changes.** The file that
  keeps it in a fixed form is listed in the same way, and its version is
  still in the code. That the code says what the file says is a test of
  `teigdeig-testkit`.
* The code names each interface in its promised version and in no other.
  Tests are not read for this: a test may ask for a version that does not
  exist, to see it refused.

What it does not hold: tags. A gate sees files, not the tags of the host;
`docs/src/project/releases.md` says what protects a tag.
"""

from __future__ import annotations

import datetime
import hashlib
import os
import re
import tomllib
from pathlib import Path

from .common import ROOT

# The owner's. See the docstring.
OWNER_DECIDED_MAJOR = 0

# The owner's. An interface that others build on: how the code names its
# version, and the version that is promised (0: provisional).
PROMISED: dict[str, tuple[str, int]] = {
    "the public contract": (r"/content/v(\d+)\b", 0),
    "a format of the public contract": (r"teigdeig\.content-[a-z]+/(\d+)", 0),
    "the studio's interface for programs": (r"\"/v(\d+)/", 0),
}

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

# Released schemas: the file that keeps one version of a schema in its fixed
# form, `schemas/ID-VERSION.txt`, the release that froze it, its SHA-256.
RELEASED_SCHEMAS = {
    "schemas/article-1.txt": (
        "0.1.0",
        "86f5434885e00cae02f88af0f50c1138abe53a38c660e2ae8799a3bb308e0bef",
    ),
    "schemas/event-1.txt": (
        "0.1.0",
        "dad4ccd07b91c019b399712dbbcd7553339aaf011f27eac76225c3404a01ef32",
    ),
}
# Where the code defines the schemas, and how it names a version there.
SCHEMAS_IN_CODE = "crates/core/src/content.rs"
SCHEMA_IN_CODE = re.compile(r'\bid: "([a-z0-9-]+)",\s+version: (\d+),')

NOTHING_UNRELEASED = "Nothing yet."
# Folders that hold nothing of ours, or nothing that is committed: these,
# and every folder whose name begins with a point.
SKIPPED = {"node_modules", "target"}

VERSION = re.compile(r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(-dev)?$")
HEADING = re.compile(r"^(#{1,6})[ \t]+(.+?)[ \t]*$", re.MULTILINE)
UNDERLINED = re.compile(r"^(.+)\n(?:=+|-+)[ \t]*$", re.MULTILINE)
LIKE_A_VERSION = re.compile(r"^\[?[vV]?\d+\.\d+")
RELEASED = re.compile(r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*) — (\d{4}-\d{2}-\d{2})$")


def files_named(root: Path, wanted: str) -> list[Path]:
    """Every file of that name or ending in the tree, without the folders
    that hold nothing of ours."""
    found = []
    for folder, folders, names in os.walk(root):
        folders[:] = sorted(name for name in folders if name not in SKIPPED and not name.startswith("."))
        found += [Path(folder) / name for name in sorted(names) if name.endswith(wanted)]
    return found


def shown(version: tuple[int, int, int]) -> str:
    return ".".join(str(part) for part in version)


def problems(
    root: Path = ROOT,
    released: dict[str, tuple[str, str]] | None = None,
    promised: dict[str, tuple[str, int]] | None = None,
    schemas: dict[str, tuple[str, str]] | None = None,
) -> list[str]:
    found: list[str] = []
    released = RELEASED_MIGRATIONS if released is None else released
    promised = PROMISED if promised is None else promised
    schemas = RELEASED_SCHEMAS if schemas is None else schemas

    # ---------------------------------------------------- released migrations
    for name, (version_of, digest) in released.items():
        path = root / name
        if not path.is_file():
            found.append(f"{name}: the migration was released with {version_of} and is gone; a released migration stays")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            found.append(
                f"{name}: the migration was released with {version_of} and has changed; "
                "a schema changes by a new migration, never by editing a released one"
            )

    # ------------------------------------------------------- released schemas
    code = root / SCHEMAS_IN_CODE
    defined = set(SCHEMA_IN_CODE.findall(code.read_text(encoding="utf-8"))) if code.is_file() else set()
    for name, (version_of, digest) in schemas.items():
        path = root / name
        if not path.is_file():
            found.append(f"{name}: the schema was released with {version_of} and its file is gone; it stays")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            found.append(
                f"{name}: the schema was released with {version_of} and has changed; "
                "a released version never changes, a change is a new version"
            )
        schema, _, number = Path(name).stem.rpartition("-")
        if (schema, number) not in defined:
            found.append(
                f"{name}: the schema was released with {version_of} and its version is not in the code "
                f"({SCHEMAS_IN_CODE}); a released version stays"
            )

    # ------------------------------------------------------------ the version
    with (root / "Cargo.toml").open("rb") as file:
        manifest = tomllib.load(file)
    if "package" in manifest:
        found.append("Cargo.toml: the root is a workspace and no package; a package would carry a version of its own")
    version = str(manifest.get("workspace", {}).get("package", {}).get("version", ""))
    match = VERSION.match(version)
    if not match:
        found.append(
            f"Cargo.toml: the version of the workspace is {version!r}; a version is three numbers, "
            "MAJOR.MINOR.PATCH, with nothing behind them but -dev"
        )
    elif int(match.group(1)) != OWNER_DECIDED_MAJOR:
        found.append(
            f"Cargo.toml: the version {version} is of series {match.group(1)}; a major version is the owner's "
            f"explicit decision, and the decided one is {OWNER_DECIDED_MAJOR} (decision record 0017)"
        )
    for manifest_path in files_named(root, "Cargo.toml"):
        if manifest_path == root / "Cargo.toml":
            continue
        with manifest_path.open("rb") as file:
            package = tomllib.load(file).get("package", {})
        if package.get("version") != {"workspace": True}:
            name = manifest_path.relative_to(root).as_posix()
            found.append(f"{name}: a crate takes its version from the workspace (version.workspace = true)")

    # ---------------------------------------------------------- the changelog
    changelog = (root / "CHANGELOG.md").read_text(encoding="utf-8")
    headings = [(len(marks), title, at.start()) for at in HEADING.finditer(changelog) for marks, title in [at.groups()]]
    for at in UNDERLINED.finditer(changelog):
        if LIKE_A_VERSION.match(at.group(1).strip()):
            found.append(f"CHANGELOG.md: “{at.group(1).strip()}” is headed like a version; a release is a section “## MAJOR.MINOR.PATCH — YYYY-MM-DD”")
    sections = [(title, start) for level, title, start in headings if level == 2]
    for level, title, _ in headings:
        if level != 2 and LIKE_A_VERSION.match(title):
            found.append(f"CHANGELOG.md: “{title}” is headed like a version; a release is a section “## MAJOR.MINOR.PATCH — YYYY-MM-DD”")
    unreleased_first = [title for title, _ in sections[:1]] == ["Unreleased"]
    if not unreleased_first:
        found.append("CHANGELOG.md: the first section is “Unreleased”")
    releases: list[tuple[int, int, int]] = []
    days: list[datetime.date] = []
    for title, _ in sections[1:] if unreleased_first else sections:
        at = RELEASED.match(title)
        day = None
        if at:
            try:
                day = datetime.date.fromisoformat(at.group(4))
            except ValueError:
                day = None
        if not at or day is None:
            found.append(
                f"CHANGELOG.md: the section “{title}” is not a release; a release is written "
                "“MAJOR.MINOR.PATCH — YYYY-MM-DD”, with a day that exists and without a letter in front"
            )
            continue
        releases.append((int(at.group(1)), int(at.group(2)), int(at.group(3))))
        days.append(day)
    in_order = releases == sorted(releases, reverse=True) and len(set(releases)) == len(releases)
    if not in_order:
        found.append("CHANGELOG.md: the releases stand newest first, each once; versions are compared as numbers")
    elif days != sorted(days, reverse=True):
        found.append("CHANGELOG.md: a release has an earlier day than the release before it")
    unreleased = NOTHING_UNRELEASED
    if unreleased_first:
        # What stands between that heading and the next heading of any kind.
        body = changelog[sections[0][1] :].split("\n", 1)[-1]
        ends = [at.start() for at in (HEADING.search(body), UNDERLINED.search(body)) if at]
        unreleased = body[: min(ends, default=len(body))].strip()

    # ------------------------------------- the version beside the changelog
    if match and releases and in_order:
        current = (int(match.group(1)), int(match.group(2)), int(match.group(3)))
        newest = releases[0]
        if match.group(4):
            following = {
                (newest[0], newest[1], newest[2] + 1),
                (newest[0], newest[1] + 1, 0),
                (newest[0] + 1, 0, 0),
            }
            if current not in following:
                found.append(
                    f"Cargo.toml: the version {version} is not on its way to a release that follows "
                    f"the newest one, {shown(newest)}: the next second number, or the next third"
                )
        else:
            if current != newest:
                found.append(
                    f"Cargo.toml: the version {version} has no suffix, so it is a release, "
                    f"and the newest release in the changelog is {shown(newest)}"
                )
            if unreleased != NOTHING_UNRELEASED:
                found.append(
                    f"CHANGELOG.md: the version {version} has no suffix, so this is a release, "
                    f"and something stands under “Unreleased”; in a release that section says “{NOTHING_UNRELEASED}”"
                )
            for path in files_named(root / "migrations", ".sql"):
                name = path.relative_to(root).as_posix()
                if name not in released:
                    found.append(
                        f"{name}: the version {version} has no suffix, so this is a release, "
                        "and the migration is not in the list of released ones (tools/checks/release.py)"
                    )

    # ---------------------------------------- the versions of the interfaces
    sources = [
        (path.relative_to(root).as_posix(), path.read_text(encoding="utf-8"))
        for top in ("crates", "workers")
        for path in files_named(root / top, ".rs")
        if path.name != "tests.rs" and "tests" not in path.relative_to(root).parts
    ]
    for interface, (pattern, number) in promised.items():
        named = 0
        for name, text in sources:
            for at in re.finditer(pattern, text):
                named += 1
                if int(at.group(1)) != number:
                    line = text.count("\n", 0, at.start()) + 1
                    found.append(
                        f"{name}:{line}: {interface} is named in version {at.group(1)}, and the promised one is "
                        f"{number}; a step of an interface is the owner's explicit decision (decision record 0017)"
                    )
        if not named:
            found.append(f"tools/checks/release.py: no code names {interface}; this check would prove nothing")
    return found
