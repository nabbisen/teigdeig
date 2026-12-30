"""Where proofs of access are made, and where SQL is run as text (decision
records 0010 and 0013).

Three functions are public, because the crate that uses each is not the
crate that has it, and each is meant for one place. No compiler says so;
this check does.

* `authorize` makes the proof that a principal may act in a tenant. It is
  named in `crates/app/src/control.rs` only, in the one function that reads
  the membership from the registry and authorizes with what it read.
* `authorize_operator` makes the proof that a request is the operator's. It
  is named in `crates/api/src/sign_in.rs` only, where a request signs in.
* `execute_text` runs SQL that is given as text, below the catalogue of
  statements. It is named in the adapter itself and in the probe only: the
  studio runs statements of the catalogue, through the port.

Tests make proofs as they need them: that is how a test says who asks. So
does the test kit, which is no part of the product. Neither runs SQL as
text through the adapter.

The check reads names, not types. A name that is spelled in code outside
its places is reported wherever it stands, also in an import, so that it
cannot come in under another name. That makes it a net and not a proof:
the proof is the review of the few places that are allowed.
"""

from __future__ import annotations

import re
from pathlib import Path
from typing import NamedTuple

from .common import ROOT, relative, rust_sources
from .placement import is_test_file


class Rule(NamedTuple):
    name: str
    # Files, or folders with a slash at their end, where the name may stand.
    places: tuple[str, ...]
    # Whether tests and the test kit may name it as well.
    tests: bool
    why: str


TEST_KIT = "crates/testkit/"
RULES = (
    Rule(
        "authorize",
        ("crates/core/src/authz.rs", "crates/app/src/control.rs"),
        True,
        "the proof of access to a tenant is made where the membership was read: crates/app/src/control.rs",
    ),
    Rule(
        "authorize_operator",
        ("crates/core/src/authz.rs", "crates/api/src/sign_in.rs"),
        True,
        "the proof of the operator is made where a request signs in: crates/api/src/sign_in.rs",
    ),
    Rule(
        "execute_text",
        ("workers/adapters/src/database.rs", "workers/probe/src/"),
        False,
        "the product runs statements of the catalogue, through the port, and no SQL of its own",
    ),
)


def allowed(rule: Rule, name: str) -> bool:
    if rule.tests and (is_test_file(name) or name.startswith(TEST_KIT)):
        return True
    return any(name == place or (place.endswith("/") and name.startswith(place)) for place in rule.places)


def problems(root: Path = ROOT) -> list[str]:
    found: list[str] = []
    spelled = {rule.name: re.compile(rf"(?<![A-Za-z0-9_]){rule.name}(?![A-Za-z0-9_])") for rule in RULES}
    for path in rust_sources(root):
        name = relative(path, root)
        rules = [rule for rule in RULES if not allowed(rule, name)]
        if not rules:
            continue
        for number, line in enumerate(path.read_text(encoding="utf-8").split("\n"), start=1):
            # A comment may say the name: it calls nothing.
            if line.lstrip().startswith("//"):
                continue
            for rule in rules:
                if spelled[rule.name].search(line):
                    found.append(f"{name}:{number}: `{rule.name}` is named here; {rule.why}")
    return found
