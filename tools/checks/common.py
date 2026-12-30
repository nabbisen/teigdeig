"""What the checks share."""

from __future__ import annotations

import json
import re
import subprocess
from pathlib import Path

# The working copy that these checks are part of. A check takes the tree
# that it looks at as an argument, so that it can be tried on a small tree
# with a planted defect (selftest.py); this is the tree that it looks at
# when nothing else is said.
ROOT = Path(__file__).resolve().parent.parent.parent

FENCED = re.compile(r"^```.*?^```[^\n]*$", flags=re.MULTILINE | re.DOTALL)
SPAN = re.compile(r"`[^`\n]*`")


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


def rust_sources(root: Path) -> list[Path]:
    return sorted([*root.glob("crates/*/src/**/*.rs"), *root.glob("workers/*/src/**/*.rs")])


def prose(text: str) -> str:
    """A document without what it shows as code. A link inside a fenced
    block or between backticks is an example, not a link."""
    return SPAN.sub("", FENCED.sub("", text))
