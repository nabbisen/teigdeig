"""The folders of the RFCs (RFC 000, the lifecycle policy).

The folder that an RFC is in says which state it is in, and the line
`**Status.**` inside the file says the same. Numbers are given once and
never reused. The index names every RFC where it is. A handoff belongs to
an RFC and has no state of its own.
"""

from __future__ import annotations

import re
from pathlib import Path

from .common import ROOT, prose, relative

# The folder of a state, and how the status of an RFC in it begins.
STATES = {
    "draft": ("Draft",),
    "proposed": ("Proposed",),
    "accepted": ("Accepted",),
    "done": ("Implemented",),
    "archive": ("Withdrawn", "Superseded by RFC "),
}
OTHER_FOLDERS = {"handoffs", "templates"}
NAME = re.compile(r"^(\d{3})-[a-z0-9]+(-[a-z0-9]+)*\.md$")
STATUS = re.compile(r"^\*\*Status\.\*\*\s+(.+)$", flags=re.MULTILINE)
LINK = re.compile(r"\]\(([^)#\s]+)(#[^)\s]*)?\)")


def links(text: str) -> list[str]:
    """The targets of the links of a document, outside its code."""
    return [target for target, _ in LINK.findall(prose(text))]


def problems(root: Path = ROOT) -> list[str]:
    found: list[str] = []
    folder = root / "rfcs"
    index = folder / "README.md"
    if not index.is_file():
        return ["rfcs/README.md: the index of the RFCs is missing"]
    for entry in sorted(folder.iterdir()):
        if entry.is_dir() and entry.name not in STATES and entry.name not in OTHER_FOLDERS:
            found.append(f"{relative(entry, root)}: not a folder of the lifecycle")
        if entry.is_file() and entry.name != "README.md":
            found.append(f"{relative(entry, root)}: an RFC lives in the folder of its state")

    numbers: dict[str, str] = {}
    stems: set[str] = set()
    documents = [index]
    for state, beginnings in STATES.items():
        for path in sorted((folder / state).glob("*")):
            name = relative(path, root)
            match = NAME.match(path.name)
            if not path.is_file() or not match:
                found.append(f"{name}: an RFC is a file named NNN-words.md")
                continue
            documents.append(path)
            number = match.group(1)
            if number in numbers:
                found.append(f"{name}: the number {number} is also the one of {numbers[number]}")
            numbers.setdefault(number, name)
            stems.add(path.stem)
            text = path.read_text(encoding="utf-8")
            if not text.startswith(f"# RFC {number} — "):
                found.append(f"{name}: the title is `# RFC {number} — …`")
            status = STATUS.search(text)
            if not status:
                found.append(f"{name}: needs a line `**Status.**`")
            elif not status.group(1).startswith(beginnings):
                found.append(
                    f"{name}: the status is “{status.group(1)}”, and the folder {state}/ "
                    f"means {' or '.join(b.strip() for b in beginnings)}"
                )
            inside = "./" + name.removeprefix("rfcs/")
            listed = set(links(index.read_text(encoding="utf-8")))
            if inside not in listed and inside.removeprefix("./") not in listed:
                found.append(f"{name}: the RFC is not in rfcs/README.md")

    handoffs = folder / "handoffs"
    for directory in sorted(handoffs.glob("*")) if handoffs.is_dir() else []:
        if directory.is_file():
            if directory.name != "README.md":
                found.append(f"{relative(directory, root)}: a handoff is a folder named after its RFC")
            continue
        if directory.name not in stems:
            found.append(f"{relative(directory, root)}: there is no RFC of this name")
        for state in STATES:
            if (directory / state).exists():
                found.append(f"{relative(directory / state, root)}: a handoff has no state of its own")
        documents.extend(sorted(directory.rglob("*.md")))

    for document in documents:
        for target in links(document.read_text(encoding="utf-8")):
            if "://" in target or target.startswith("mailto:"):
                continue
            if not (document.parent / target).exists():
                found.append(f"{relative(document, root)}: the link to {target} leads nowhere")
    return found
