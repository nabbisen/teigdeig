"""Where sessions and proofs of access are made, where SQL is run as text, and
what may implement the stores and the ports (decision records 0010, 0013 and
0020).

The sessions, their makers and the seal of a store are one module of the use
cases, `crates/app/src/access.rs`. Its fields are private to it, so what it
holds is all that can make a session. Its digest stands here: any change of
it is a change of this check too, and is read as one. `sha256sum
crates/app/src/access.rs` computes it.

Whoever can name a principal can open that principal's session, and the
identifier of a principal is no secret. So what says whom a request acts for
is named where it is needed and nowhere else:

* `open_operator`, `find_principal`, `open_session` and `tenants_of` are
  each named once in the file of the sign-in, `crates/api/src/sign_in.rs`,
  and nowhere else in the product. The value that the sign-in makes opens a
  tenant's session and lists the tenants for the principal that it names, so
  the handlers have no need of ports, and no way to ask for anybody else.

None of the four comes in under another name, and where one is made it is
named once: a second naming there would hand it on.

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

import hashlib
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
    # Files where it stands exactly so often.
    counted: tuple[tuple[str, int], ...] = ()


class Pinned(NamedTuple):
    file: str
    digest: str


# The module that makes a session, and the line that makes it the module
# `access` of the use cases.
MODULE = Pinned("crates/app/src/access.rs", "a6506e2785d6ebc700d7c13881b121c8efb3b75a7ef2cd0ce0ffee2d4a51a40a")
DECLARES = ("crates/app/src/lib.rs", " pub mod access ; ")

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
        "open_operator",
        ("crates/app/src/access.rs", "crates/api/src/sign_in.rs"),
        True,
        "the operator's session is opened where a request signs in, in one place of crates/api/src/sign_in.rs",
        (("crates/api/src/sign_in.rs", 1),),
    ),
    Rule(
        "find_principal",
        ("crates/app/src/control.rs", "crates/api/src/sign_in.rs"),
        True,
        "a principal is looked up where a request signs in, in one place of crates/api/src/sign_in.rs",
        (("crates/app/src/control.rs", 1), ("crates/api/src/sign_in.rs", 1)),
    ),
    Rule(
        "open_session",
        ("crates/app/src/access.rs", "crates/api/src/sign_in.rs"),
        True,
        "a tenant's session is opened for the principal that signed in, in one place of crates/api/src/sign_in.rs",
        (("crates/api/src/sign_in.rs", 1),),
    ),
    Rule(
        "tenants_of",
        ("crates/app/src/control.rs", "crates/api/src/sign_in.rs"),
        True,
        "the tenants of a principal are listed for the principal that signed in, in one place of "
        "crates/api/src/sign_in.rs",
        (("crates/app/src/control.rs", 1), ("crates/api/src/sign_in.rs", 1)),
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
    # The test of what ports of somebody's own making reach.
    Place("Ports", "crates/testkit/src/borrowed_ports/tests.rs"),
    Place("SqlExecutor", "crates/testkit/src/borrowed_ports/tests.rs"),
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


def module_problems(root: Path, module: Pinned) -> list[str]:
    path = root / module.file
    if not path.is_file():
        return [f"{module.file}: there is no such file, and it is the module that makes sessions"]
    found = []
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    if digest != module.digest:
        found.append(
            f"{module.file}: the module that makes sessions has changed; read what changed, then put the new "
            f"digest, {digest}, in tools/checks/proofs.py"
        )
    declaring, line = DECLARES
    if not (root / declaring).is_file() or line not in Code((root / declaring).read_text(encoding="utf-8")).text:
        found.append(f"{declaring}: the module of {module.file} is declared here, as `{line.strip()[:-2]};`")
    return found


def problems(root: Path = ROOT, places: tuple[Place, ...] = PORT_PLACES, module: Pinned = MODULE) -> list[str]:
    found = module_problems(root, module)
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
            lines = code.found(f" {rule.name}(?= )")
            if not allowed(root, rule, name):
                for number in sorted(set(lines)):
                    found.append(f"{name}:{number}: `{rule.name}` is named here; {rule.why}")
                continue
            for number in code.found(f" {rule.name} as "):
                found.append(f"{name}:{number}: `{rule.name}` comes in under another name here; {rule.why}")
            expected = dict(rule.counted).get(name)
            if expected is not None and len(lines) != expected:
                found.append(
                    f"{name}: `{rule.name}` stands {len(lines)} times here and the check allows {expected}; {rule.why}"
                )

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
