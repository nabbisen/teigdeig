"""Where proofs of access are made, where SQL is run as text, and what may
implement the stores and the ports (decision records 0010 and 0013).

Three functions are public, because the crate that uses each is not the
crate that has it, and each is meant for one place. No compiler says so;
this check does.

* `authorize` makes the proof that a principal may act in a tenant. It is
  named in `crates/app/src/access.rs` only, in the one function that reads
  the membership from the registry and authorizes with what it read.
* `authorize_operator` makes the proof that a principal is the operator. It
  is named in `crates/app/src/access.rs` only, in the one function that
  compares with the principal that the ports name.
* `execute_text` runs SQL that is given as text, below the catalogue of
  statements. It is named in the adapter itself and in the probe only: the
  studio runs statements of the catalogue, through the port.

Tests make proofs as they need them: that is how a test says who asks. So
does the test kit, which is no part of the product. Neither runs SQL as
text through the adapter. A file is one of tests only if it is reached
through a module of tests (`placement`).

The check reads names, not types. A name that is spelled in code outside
its places is reported wherever it stands, also in an import, so that it
cannot come in under another name. It reads words, as every check of Rust
does: a name in a comment or in a string calls nothing and is not counted. That makes it a net and not a proof:
the proof is the review of the few places that are allowed.

A proof is worth what the stores are that answered it. So what implements
`Ports`, the SQL port or the bucket port owns the stores, and each place
where one is implemented is listed here; none of the three comes in under
another name. And a proof is a type, which only safe code cannot forge: the
workspace forbids `unsafe`, and every crate takes the lints of the
workspace.
"""

from __future__ import annotations

import tomllib
from pathlib import Path
from typing import NamedTuple

from .common import ROOT, files_named, relative, rust_sources
from .placement import is_test_file
from .rust import Code


class Rule(NamedTuple):
    name: str
    # Files, or folders with a slash at their end, where the name may stand.
    places: tuple[str, ...]
    # Whether tests and the test kit may name it as well.
    tests: bool
    why: str


# A crate that the check of the layers lists as made for tests. The other two
# name no proof, and are not exempt.
TEST_KIT = "crates/testkit/"
RULES = (
    Rule(
        "authorize",
        ("crates/core/src/authz.rs", "crates/app/src/access.rs"),
        True,
        "the proof of access to a tenant is made where the membership was read: crates/app/src/access.rs",
    ),
    Rule(
        "authorize_operator",
        ("crates/core/src/authz.rs", "crates/app/src/access.rs"),
        True,
        "the proof of the operator is made where it is compared with what the ports name: crates/app/src/access.rs",
    ),
    Rule(
        "execute_text",
        ("workers/adapters/src/database.rs", "workers/probe/src/"),
        False,
        "the product runs statements of the catalogue, through the port, and no SQL of its own",
    ),
)


class Place(NamedTuple):
    port: str
    file: str


PORTS = ("Ports", "SqlExecutor", "Bucket")
# Where each may be implemented: the adapters, the studio's `Platform`, and
# the stand-ins of the test kit. A later place is one more line here and one
# more case in the self-test; so is an example of the test kit that must not
# compile and implements a port to show why.
PORT_PLACES = (
    Place("Ports", "workers/studio/src/platform.rs"),
    Place("Ports", "crates/testkit/src/world.rs"),
    # Examples that must not compile: each lends out, as its own, what other
    # ports hold.
    Place("Ports", "crates/testkit/examples/registry_seal_handed_out.rs"),
    Place("Ports", "crates/testkit/examples/tenant_data_seal_handed_out.rs"),
    Place("Ports", "crates/testkit/examples/bucket_seal_handed_out.rs"),
    Place("Ports", "crates/testkit/examples/operator_seal_handed_out.rs"),
    Place("SqlExecutor", "workers/adapters/src/database.rs"),
    Place("SqlExecutor", "crates/testkit/src/sqlite.rs"),
    Place("Bucket", "workers/adapters/src/bucket.rs"),
    Place("Bucket", "crates/testkit/src/bucket.rs"),
    Place("Bucket", "crates/testkit/src/contracts/tests.rs"),
)
BRACKETS = {"<": 1, "(": 1, "[": 1, ">": -1, ")": -1, "]": -1}


def implementations(code: Code) -> list[tuple[str, int]]:
    """Every `impl Trait for Type` of a source: the name of the trait, which
    is the last one of its path, and the line."""
    blocks = []
    for at, word in enumerate(code.words):
        if word != "impl":
            continue
        depth, name = 0, ""
        for later in code.words[at + 1 :]:
            depth += BRACKETS.get(later, 0)
            if depth == 0:
                if later == "{":
                    break
                if later == "for":
                    blocks.append((name, code.lines[at]))
                    break
                if later.isidentifier():
                    name = later
    return blocks


def allowed(root: Path, rule: Rule, name: str) -> bool:
    if rule.tests and (is_test_file(root, name) or name.startswith(TEST_KIT)):
        return True
    return any(name == place or (place.endswith("/") and name.startswith(place)) for place in rule.places)


def problems(root: Path = ROOT, places: tuple[Place, ...] = PORT_PLACES) -> list[str]:
    found: list[str] = []
    for path in rust_sources(root):
        name = relative(path, root)
        code = Code(path.read_text(encoding="utf-8"))
        for port, number in implementations(code):
            if port in PORTS and Place(port, name) not in places:
                found.append(
                    f"{name}:{number}: `{port}` is implemented here; what implements it owns the stores, "
                    "and the places that may are listed in tools/checks/proofs.py"
                )
        for number in code.found(f" (?:{'|'.join(PORTS)}) as "):
            found.append(
                f"{name}:{number}: a port comes in under another name here, under which what implements it "
                "would not be seen"
            )
        for rule in RULES:
            if not allowed(root, rule, name):
                for number in sorted(set(code.found(f" {rule.name}(?= )"))):
                    found.append(f"{name}:{number}: `{rule.name}` is named here; {rule.why}")

    for path in files_named(root, "Cargo.toml"):
        name = relative(path, root)
        manifest = tomllib.loads(path.read_text(encoding="utf-8"))
        if path == root / "Cargo.toml":
            forbidden = manifest.get("workspace", {}).get("lints", {}).get("rust", {}).get("unsafe_code")
            if forbidden != "forbid":
                found.append(f'{name}: the workspace forbids `unsafe` (`unsafe_code = "forbid"` in its lints)')
        if "package" in manifest and manifest.get("lints") != {"workspace": True}:
            found.append(f"{name}: a crate takes the lints of the workspace (`[lints] workspace = true`)")
    return found
