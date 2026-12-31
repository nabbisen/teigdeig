"""What the checks share."""

from __future__ import annotations

import json
import os
import re
import subprocess
from pathlib import Path
from typing import NamedTuple

# The working copy that these checks are part of. A check takes the tree
# that it looks at as an argument, so that it can be tried on a small tree
# with a planted defect (selftest.py); this is the tree that it looks at
# when nothing else is said.
ROOT = Path(__file__).resolve().parent.parent.parent

FENCED = re.compile(r"^```.*?^```[^\n]*$", flags=re.MULTILINE | re.DOTALL)
SPAN = re.compile(r"`[^`\n]*`")

# The private working folder that some working copies have. It is spelled in
# two parts so that no file of the repository names it.
PRIVATE_FOLDER = ".git-" + "exclude"
# The folders at the root of a working copy that are no part of the tree:
# what the builds and the package manager make, the history, the pinned
# tools, the private working folder. Only at the root: deeper down, a folder
# of one of these names may hold a module.
NOT_THE_TREE = ("target", "node_modules", ".git", ".tools", PRIVATE_FOLDER)


class Alternative(NamedTuple):
    """One way of writing what a rule forbids, and something that is written
    so. Each alternative of a forbidding pattern has its sample: the
    self-test plants it, sees it reported, leaves the alternative out and
    sees it pass."""

    pattern: str
    sample: str


def either(alternatives: tuple[Alternative, ...]) -> str:
    """A pattern that matches what any of the alternatives matches. Of no
    alternatives, it matches nothing."""
    return "(?:" + ("|".join(f"(?:{one.pattern})" for one in alternatives) or "(?!)") + ")"


def tracked_files(root: Path) -> list[Path]:
    """Every file that is committed or would be: what git tracks, and what
    it neither tracks nor ignores."""
    listed = subprocess.run(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"],
        cwd=root,
        capture_output=True,
        check=True,
    ).stdout
    paths = (root / name.decode() for name in listed.split(b"\0") if name)
    return sorted(path for path in paths if path.is_file())


def relative(path: Path, root: Path) -> str:
    return path.relative_to(root).as_posix()


def read_jsonc(path: Path) -> dict:
    """Reads JSON whose comments stand on lines of their own."""
    lines = path.read_text(encoding="utf-8").split("\n")
    return json.loads("\n".join(line for line in lines if not line.lstrip().startswith("//")))


def walk(root: Path) -> tuple[list[Path], list[Path]]:
    """Every file of the tree, and every folder of it that is a link and is
    therefore not looked into. A check that looks for what must not be there
    finds files by what they are, wherever they lie."""
    files: list[Path] = []
    links: list[Path] = []
    for folder, folders, names in os.walk(root):
        here = Path(folder)
        if here == root:
            folders[:] = [name for name in folders if name not in NOT_THE_TREE]
        links += [here / name for name in folders if (here / name).is_symlink()]
        files += [here / name for name in names]
    return sorted(files), sorted(links)


def files_named(root: Path, ending: str) -> list[Path]:
    """The files of the tree whose names end so."""
    return [path for path in walk(root)[0] if path.name.endswith(ending)]


def rust_sources(root: Path) -> list[Path]:
    return files_named(root, ".rs")


def prose(text: str) -> str:
    """A document without what it shows as code. A link inside a fenced
    block or between backticks is an example, not a link."""
    return SPAN.sub("", FENCED.sub("", text))
