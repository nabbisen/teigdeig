"""The workflows of continuous integration.

A workflow runs other people's code with a token of this repository. Three
rules keep that small:

* An action is named by its commit. A tag or a branch can be moved to
  other code after it was reviewed; a commit cannot.
* A workflow says what its token may do, once, for all of its jobs, and
  the token may only read.
* No workflow runs with the rights of the trunk on code from outside.
"""

from __future__ import annotations

import re
from pathlib import Path

from .common import ROOT, relative

USES = re.compile(r"^\s*(?:-\s*)?uses:\s*(\S+)", flags=re.MULTILINE)
PINNED = re.compile(r"^[\w.-]+/[\w./-]+@[0-9a-f]{40}$")
PERMISSIONS = re.compile(r"^permissions:[ \t]*\n((?:[ \t]+\S.*\n?)+)", flags=re.MULTILINE)
INLINE = re.compile(r"^permissions:[ \t]*\S", flags=re.MULTILINE)
GRANT = re.compile(r"^[ \t]+([\w-]+):\s*(\S+)\s*$", flags=re.MULTILINE)


def problems(root: Path = ROOT) -> list[str]:
    found: list[str] = []
    folder = root / ".github" / "workflows"
    for path in sorted([*folder.glob("*.yml"), *folder.glob("*.yaml")]) if folder.is_dir() else []:
        name = relative(path, root)
        text = path.read_text(encoding="utf-8")
        for action in USES.findall(text):
            action = action.strip("'\"")
            if not action.startswith("./") and not PINNED.match(action):
                found.append(f"{name}: the action {action} is not named by its commit")
        block = PERMISSIONS.search(text)
        if INLINE.search(text):
            found.append(f"{name}: the permissions are a list of what the token may read, each on its own line")
        elif not block:
            found.append(f"{name}: the workflow does not say what its token may do")
        else:
            for scope, level in GRANT.findall(block.group(1)):
                if level not in ("read", "none"):
                    found.append(f"{name}: the token may {level} {scope}; a workflow may only read")
        if re.search(r"^[ \t]+permissions:", text, flags=re.MULTILINE):
            found.append(f"{name}: a job sets permissions of its own; they are set once, for the workflow")
        if "pull_request_target" in text:
            found.append(f"{name}: pull_request_target runs with the rights of the trunk on code from outside")
    return found
