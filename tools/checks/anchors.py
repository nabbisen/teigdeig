"""The anchors of the book.

A link may lead to a heading inside a page: `delivery.md#what-a-request-costs`.
The link checker of the book confirms that the page exists and does not
look for the heading, so a heading that is renamed would leave a link that
opens the page at its top without anybody noticing.

This check is part of the `docs` gate. It runs after the book is built and
reads what the builder made: the identifiers that a page really has, not a
guess at how they are derived.
"""

from __future__ import annotations

import re
from pathlib import Path

from .common import ROOT, prose, relative

LINK = re.compile(r"\]\(([^)#\s]*)#([^)\s]+)\)")
IDENTIFIER = re.compile(r'\bid="([^"]+)"')


def problems(root: Path = ROOT) -> list[str]:
    source = (root / "docs" / "src").resolve()
    built = root / "docs" / "book" / "html"
    found: list[str] = []
    identifiers: dict[Path, set[str]] = {}

    def of(page: Path) -> set[str] | None:
        """The identifiers of the built form of a page of the book."""
        html = built / page.relative_to(source).with_suffix(".html")
        if html not in identifiers:
            if not html.is_file():
                return None
            identifiers[html] = set(IDENTIFIER.findall(html.read_text(encoding="utf-8")))
        return identifiers[html]

    for page in sorted(source.rglob("*.md")):
        for target, fragment in LINK.findall(prose(page.read_text(encoding="utf-8"))):
            if "://" in target:
                continue
            aim = (page.parent / target).resolve() if target else page
            if source not in aim.parents:
                # A file outside the book: the builder's checker has it.
                continue
            known = of(aim)
            if known is None:
                found.append(f"{relative(page, root.resolve())}: the link to {target}#{fragment} names a page that was not built")
            elif fragment not in known:
                found.append(f"{relative(page, root.resolve())}: the page {target or page.name} has no heading #{fragment}")
    return found
