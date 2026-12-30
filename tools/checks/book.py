"""The shape of the documentation.

* Every page of the book is in its table of contents: a page that nobody
  can find is not documentation.
* Every decision record is in the index of decision records, is numbered
  without gaps, and says which state it is in.
* The files that a reader expects at the top of a repository are there.

The links between pages are checked by the `docs` gate, which builds the
book.
"""

from __future__ import annotations

import re
from pathlib import Path

from .common import ROOT, prose, relative

TOP_LEVEL = ("README.md", "LICENSE", "NOTICE", "ROADMAP.md", "CHANGELOG.md", "CONTRIBUTING.md", "SECURITY.md")
ADR_NAME = re.compile(r"^(\d{4})-[a-z0-9]+(-[a-z0-9]+)*\.md$")
ADR_STATES = ("Proposed", "Accepted", "Deferred", "Rejected", "Superseded")
LINK = re.compile(r"\]\(([^)#\s]+)(#[^)\s]*)?\)")


def problems(root: Path = ROOT) -> list[str]:
    found: list[str] = []
    for name in TOP_LEVEL:
        if not (root / name).is_file():
            found.append(f"{name}: is missing")

    source = root / "docs" / "src"
    summary = source / "SUMMARY.md"
    if not summary.is_file():
        return found + ["docs/src/SUMMARY.md: is missing"]
    listed = {
        (source / target).resolve()
        for target, _ in LINK.findall(prose(summary.read_text(encoding="utf-8")))
        if "://" not in target
    }
    for page in sorted(source.rglob("*.md")):
        if page != summary and page.resolve() not in listed:
            found.append(f"{relative(page, root)}: the page is not in docs/src/SUMMARY.md")
    for target in sorted(listed):
        if not target.is_file():
            found.append(f"docs/src/SUMMARY.md: names a page that does not exist: {target.name}")

    records = source / "adr"
    index = (records / "index.md").read_text(encoding="utf-8") if (records / "index.md").is_file() else ""
    numbers: list[int] = []
    for record in sorted(records.glob("*.md")):
        if record.name == "index.md":
            continue
        match = ADR_NAME.match(record.name)
        if not match:
            found.append(f"{relative(record, root)}: a decision record is named NNNN-words.md")
            continue
        numbers.append(int(match.group(1)))
        if f"({record.name})" not in index:
            found.append(f"{relative(record, root)}: the record is not in docs/src/adr/index.md")
        text = record.read_text(encoding="utf-8")
        state = re.search(r"^\*\*Status\.\*\*\s+(\w+)", text, flags=re.MULTILINE)
        if not state or state.group(1) not in ADR_STATES:
            found.append(f"{relative(record, root)}: needs a line `**Status.**` with one of {', '.join(ADR_STATES)}")
        if not text.startswith(f"# {match.group(1)} — "):
            found.append(f"{relative(record, root)}: the title starts with its number: `# {match.group(1)} — …`")
    if numbers != list(range(1, len(numbers) + 1)):
        found.append("docs/src/adr: the decision records are numbered from 0001 without gaps")
    return found
