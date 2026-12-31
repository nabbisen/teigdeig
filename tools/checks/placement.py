"""Where modules and tests live (the project's rules for Rust), and how code
comes into a build.

* A module `foo` is `src/foo.rs`, with its submodules in `src/foo/`. There
  is no `mod.rs`.
* Tests are apart from what they test: the tests of `src/foo.rs` are in
  `src/foo/tests.rs`, or in files under `src/foo/tests/` once that grows.
  A file of product code declares its tests (`#[cfg(test)] mod tests;`)
  and contains none.
* What is exempt as a test is compiled for tests only: every `mod tests`,
  with or without a body, stands under `#[cfg(test)]`, and a file is one of
  tests only if it is reached through such a module. In a file of product
  code, `cfg` names `test` in that one place only, also not as `cfg!`, and
  neither `test` nor `cfg` is imported under another name, under which it
  would not be seen. (`cfg_attr(test, …)` may hand over anything else.)
* The checks that read Rust read every `.rs` file of the tree, so code comes
  into a build in no way that such a search does not see: no attribute that
  sets a `path`, no `path` of a target in a manifest, no `include!`, no
  build script, no folder that is a link. `include_str!` and
  `include_bytes!` bring in text, not code, in the files that are listed.

* A macro is defined in the files that are listed. A check reads words, not
  grammar, and does not expand macros, so what a macro puts together out of
  pieces passes every rule: a `path`, an `include!`, the name of a method,
  the implementation of a port. The places where one can be written are few
  and named, and review reads them.
"""

from __future__ import annotations

import re
import tomllib
from pathlib import Path
from typing import NamedTuple

from .common import ROOT, Alternative, either, relative, walk
from .rust import Code

# The attribute of a test: bare, at the end of a path, or handed over by
# `cfg_attr`.
TEST_ATTRIBUTES = (
    Alternative(r" # \[ test(?= )", "#[test]\nfn it_works() {}"),
    Alternative(r" # \[ (?::: )?(?:\w+ :: )+test(?= )", "#[tokio::test]\nasync fn it_works() {}"),
    Alternative(
        r" # \[ cfg_attr \( [^\]]*?, (?::: )?(?:\w+ :: )*test(?= )", "#[cfg_attr(all(), test)]\nfn it_works() {}"
    ),
)
# A `cfg` that names `test`, outside or inside what it stands over, also when
# `cfg_attr` hands it over. Its one place is over a module that is declared.
TEST_ONLY = (
    Alternative(r" # (?:! )?\[ (?:[^\]]*? )??cfg \( (?:[^\]]*? )??test(?= )", "#[cfg(test)]\npub fn helper() {}"),
)
DECLARED = re.compile(r" # \[ cfg \( test \) \] (?:pub (?:\( [^)]*\) )?)?mod \w+ ;")
# `cfg!`, which asks in code what the attribute asks of code: refused where
# what stands in its brackets names `test`.
CFG_MACRO = (Alternative(r" cfg ! (?=[(\[{])", "pub fn f() -> bool {\n    cfg!(test)\n}"),)
BRACKETS = {"(": 1, "[": 1, "{": 1, ")": -1, "]": -1, "}": -1}
# The attribute of a test, or `cfg!`, imported under another name.
RENAMED = (
    Alternative(r" use (?:[^;]*? )??test as(?= )", "use core::prelude::v1::test as check;"),
    Alternative(r" use (?:[^;]*? )??cfg as(?= )", "use core::cfg as only;"),
)

# `#[cfg(test)]` over a module: nothing stands between them but what says
# who sees it.
UNDER_CFG_TEST = re.compile(r" # \[ cfg \( test \) \] (?:pub (?:\( [^)]*\) )?)?$")


class Refused(NamedTuple):
    """One thing that is refused in every Rust source, in the words that
    `rust.Code` reads."""

    why: str
    forms: tuple[Alternative, ...]


# `let path = …`, `let mut path = …` and `self.path = …` set a variable or a
# field, and no attribute.
NO_VARIABLE = r"(?<! let)(?<! mut)(?<! \.)"
BRINGS_IN_CODE = (
    Refused(
        "`path = …` says where a module is read from; a module lies where its name says",
        (
            # As an attribute, and as the words that a macro makes one of.
            Alternative(NO_VARIABLE + r' path = ""', '#[path = "elsewhere.rs"]\nmod elsewhere;'),
            Alternative(
                NO_VARIABLE + r" path = \$",
                "macro_rules! at {\n    ($p:literal) => {\n        #[path = $p]\n        mod elsewhere;\n    };\n}",
            ),
            # An attribute whose name a macro is given.
            Alternative(
                r" # (?:! )?\[ \$ \w+ =",
                'macro_rules! set {\n    ($n:ident) => {\n        #[$n = "elsewhere.rs"]\n        mod elsewhere;\n    };\n}',
            ),
        ),
    ),
    Refused(
        "`include!` brings in code that no search for sources sees",
        (
            Alternative(r" include !", 'include!("elsewhere.txt");'),
            Alternative(r" include as ", "use std::include as bring;"),
        ),
    ),
)

# The files that may define a macro, and the ways one is defined.
MACRO_FILES = ("crates/core/src/macros.rs", "crates/core/src/id.rs", "crates/app/src/statements.rs")
DEFINES_MACRO = (
    Alternative(r" macro_rules(?= )", "macro_rules! twice {\n    () => {};\n}"),
    Alternative(
        r" # \[ proc_macro\w*(?= )", "#[proc_macro]\npub fn twice(input: TokenStream) -> TokenStream {\n    input\n}"
    ),
)

# The files that may bring in text.
TEXT_FILES = ("crates/testkit/src/sqlite.rs",)
BRINGS_IN_TEXT = (
    Alternative(r" include_str !", 'const A: &str = include_str!("a.txt");'),
    Alternative(r" include_bytes !", 'const B: &[u8] = include_bytes!("b.bin");'),
    Alternative(r" include_str as ", "use std::include_str as text;"),
    Alternative(r" include_bytes as ", "use std::include_bytes as bytes;"),
)

# The tables of a manifest that describe a target.
TARGETS = ("lib", "bin", "test", "example", "bench")


def modules_of_tests(code: Code) -> list[tuple[int, bool]]:
    """Every `mod tests` of a source, with or without a body: its line, and
    whether `#[cfg(test)]` stands over it."""
    return [
        (code.line(match.start() + 1), bool(UNDER_CFG_TEST.search(code.text, 0, match.start() + 1)))
        for match in re.finditer(r" mod tests ", code.text)
    ]


def bracketed(text: str, at: int) -> str:
    """The words of the group that the bracket at `at` opens, up to the one
    that closes it."""
    depth = 0
    for word in re.compile(r"\S+").finditer(text, at):
        depth += BRACKETS.get(word[0], 0)
        if not depth:
            break
    return text[at : word.end() + 1]


def is_test_file(root: Path, name: str) -> bool:
    """Whether a file, named from the root of the tree, is one of tests: it
    is `tests.rs`, or lies under `tests/`, and the module that it belongs to
    declares that module under `#[cfg(test)]`. The folders above the tree do
    not count: a working copy may be anywhere."""
    parts = name.split("/")
    for at, part in enumerate(parts):
        if part != ("tests.rs" if at == len(parts) - 1 else "tests"):
            continue
        owner = root / ("/".join(parts[:at]) + ".rs")
        if owner.is_file():
            declared = modules_of_tests(Code(owner.read_text(encoding="utf-8")))
            if any(covered for _, covered in declared):
                return True
    return False


def problems(
    root: Path = ROOT,
    attributes: tuple[Alternative, ...] = TEST_ATTRIBUTES,
    code_forms: tuple[Refused, ...] = BRINGS_IN_CODE,
    text_forms: tuple[Alternative, ...] = BRINGS_IN_TEXT,
    test_only: tuple[Alternative, ...] = TEST_ONLY,
    macro_forms: tuple[Alternative, ...] = DEFINES_MACRO,
    cfg_macro: tuple[Alternative, ...] = CFG_MACRO,
    renamed: tuple[Alternative, ...] = RENAMED,
) -> list[str]:
    found: list[str] = []
    files, links = walk(root)
    for link in links:
        found.append(f"{relative(link, root)}: a folder that is a link is not looked into; the tree has none")
    for path in files:
        name = relative(path, root)

        if path.name == "Cargo.toml":
            manifest = tomllib.loads(path.read_text(encoding="utf-8"))
            for kind in TARGETS:
                tables = manifest.get(kind, [])
                if any("path" in table for table in ([tables] if isinstance(tables, dict) else tables)):
                    found.append(f"{name}: [{kind}] says where its source is; a target lies where Cargo looks for it")
            if manifest.get("package", {}).get("build", False) is not False:
                found.append(f"{name}: names a build script; the tree has none")
            if (path.parent / "build.rs").is_file():
                found.append(f"{name}: has a build script, build.rs, beside it; the tree has none")
        if not path.name.endswith(".rs"):
            continue

        code = Code(path.read_text(encoding="utf-8"))
        for refused in code_forms:
            for number in code.found(either(refused.forms)):
                found.append(f"{name}:{number}: {refused.why}")
        if name not in TEXT_FILES:
            for number in code.found(either(text_forms)):
                found.append(
                    f"{name}:{number}: text is brought in here; the files that may are listed in "
                    "tools/checks/placement.py"
                )
        if name not in MACRO_FILES:
            for number in code.found(either(macro_forms)):
                found.append(
                    f"{name}:{number}: a macro is defined here; a search does not see what a macro puts together, "
                    "so the files that may define one are listed in tools/checks/placement.py"
                )
        for number, covered in modules_of_tests(code):
            if not covered:
                found.append(f"{name}:{number}: `mod tests` without `#[cfg(test)]` over it is compiled into the product")

        if path.name == "mod.rs":
            found.append(f"{name}: a module is `foo.rs` beside `foo/`, not `foo/mod.rs`")
        test_file = is_test_file(root, name)
        if path.name == "tests.rs" and not path.parent.with_suffix(".rs").is_file():
            found.append(f"{name}: there is no {relative(path.parent.with_suffix('.rs'), root)} that it tests")
        if not test_file:
            for number in sorted(set(code.found(either(attributes)))):
                found.append(f"{name}:{number}: a test in a file of product code; it belongs in tests.rs")
            for match in re.finditer(either(test_only), code.text):
                if not DECLARED.match(code.text, match.start()):
                    found.append(
                        f"{name}:{code.line(match.start() + 1)}: `#[cfg(test)]` is for declaring a module of tests "
                        "(`mod tests;`), not for code in this file, and no other `cfg` of it names `test`"
                    )
            for match in re.finditer(either(cfg_macro), code.text):
                if " test " in bracketed(code.text, match.end()):
                    found.append(
                        f"{name}:{code.line(match.start() + 1)}: `cfg!` names `test` here; code of the product "
                        "does not ask whether it is under test"
                    )
            for number in code.found(either(renamed)):
                found.append(
                    f"{name}:{number}: a test attribute, or `cfg!`, is imported under another name here, under "
                    "which it would not be seen"
                )
    return found
