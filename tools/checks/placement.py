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
  tests only if it is reached through such a module.
* Code of the product does not ask whether it is under test, in any form:
  in a file of product code the word `test` stands over the declaration of
  a module, as `#[cfg(test)] mod name;`, and nowhere else. It is the word
  that is refused and not the forms that use it, of which there is no list
  that is complete.
* Code of the product is the same in every build, so that what is tested is
  what is built. In a file of product code a word that begins with `cfg`
  stands in the same one place and no word begins with `debug_assert`; no
  crate of the product declares a feature; and no dependency inside the
  workspace is given features. The test kit is no part of the product: it
  declares the feature that compiles the examples.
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

# The word with which code asks whether it is under test: in the attribute of
# a test, in a `cfg`, in `cfg!` and `cfg_select!`, in an import under another
# name.
TEST_WORD = (Alternative(r" test(?= )", "#[test]\nfn it_works() {}"),)
# The words with which code is compiled on a condition: `cfg` in an attribute
# and `cfg!`, `cfg_attr`, `cfg_select!`, and whatever else begins so.
CONDITION_WORD = (Alternative(r" cfg\w*(?= )", "fn f() -> bool { cfg!(unix) }"),)
# The assertions that one build has and another leaves out.
DEBUG_ASSERTION = (Alternative(r" debug_assert\w*(?= )", "fn f(a: u8) { debug_assert!(a > 0); }"),)
# The one place of `test` and of `cfg` in a file of product code.
DECLARED = re.compile(r" # \[ cfg \( test \) \] (?:pub (?:\( [^)]*\) )?)?mod \w+ ;")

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

# The tables of a manifest that list dependencies.
DEPENDENCIES = ("dependencies", "dev-dependencies", "build-dependencies")

# The manifest of the crate that is no part of the product.
TEST_KIT = "crates/testkit/Cargo.toml"


def modules_of_tests(code: Code) -> list[tuple[int, bool]]:
    """Every `mod tests` of a source, with or without a body: its line, and
    whether `#[cfg(test)]` stands over it."""
    return [
        (code.line(match.start() + 1), bool(UNDER_CFG_TEST.search(code.text, 0, match.start() + 1)))
        for match in re.finditer(r" mod tests ", code.text)
    ]


def besides_declarations(code: Code, words: tuple[Alternative, ...]) -> list[int]:
    """The lines of a file where one of the words stands anywhere but over
    the declaration of a module, as `#[cfg(test)] mod name;`."""
    declared = {
        match.start() + match[0].index(word) for match in DECLARED.finditer(code.text) for word in (" cfg ", " test ")
    }
    return sorted(
        {
            code.line(match.start() + 1)
            for match in re.finditer(either(words), code.text)
            if match.start() not in declared
        }
    )


def as_table(said: object) -> dict:
    """What is said of a dependency. A version alone says nothing else."""
    return said if isinstance(said, dict) else {}


def dependencies_of(manifest: dict) -> list[tuple[str, str, dict]]:
    """Every dependency that a manifest lists: the table, the name under
    which it is listed, and what is said of it there."""
    tables = [(kind, manifest.get(kind, {})) for kind in DEPENDENCIES]
    for target, of in manifest.get("target", {}).items():
        tables += [(f"target.{target}.{kind}", of.get(kind, {})) for kind in DEPENDENCIES]
    tables.append(("workspace.dependencies", manifest.get("workspace", {}).get("dependencies", {})))
    return [(table, key, as_table(said)) for table, listed in tables for key, said in listed.items()]


def features_inside_the_workspace(manifests: dict[str, dict]) -> list[str]:
    """The dependencies on a crate of the tree that are given features."""
    crates = {manifest["package"]["name"] for manifest in manifests.values() if "package" in manifest}
    shared = {
        key: as_table(said)
        for manifest in manifests.values()
        for key, said in manifest.get("workspace", {}).get("dependencies", {}).items()
    }
    found = []
    for name, manifest in manifests.items():
        for table, key, said in dependencies_of(manifest):
            if "features" not in said:
                continue
            # With `workspace = true`, the workspace says where it comes from.
            source = shared.get(key, {}) if said.get("workspace") else said
            if "path" in source or source.get("package", key) in crates:
                found.append(
                    f"{name}: [{table}] gives features to {key}, a crate of the workspace; code of the product "
                    "is the same in every build, so no crate of the tree is given any"
                )
    return found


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
    code_forms: tuple[Refused, ...] = BRINGS_IN_CODE,
    text_forms: tuple[Alternative, ...] = BRINGS_IN_TEXT,
    test_word: tuple[Alternative, ...] = TEST_WORD,
    macro_forms: tuple[Alternative, ...] = DEFINES_MACRO,
    condition_word: tuple[Alternative, ...] = CONDITION_WORD,
    debug_assertion: tuple[Alternative, ...] = DEBUG_ASSERTION,
) -> list[str]:
    found: list[str] = []
    manifests: dict[str, dict] = {}
    files, links = walk(root)
    for link in links:
        found.append(f"{relative(link, root)}: a folder that is a link is not looked into; the tree has none")
    for path in files:
        name = relative(path, root)

        if path.name == "Cargo.toml":
            manifest = manifests[name] = tomllib.loads(path.read_text(encoding="utf-8"))
            if name != TEST_KIT and "features" in manifest:
                found.append(
                    f"{name}: has [features]; a feature is a condition on which code is compiled, and a crate of "
                    "the product declares none"
                )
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
            for number in besides_declarations(code, test_word):
                found.append(
                    f"{name}:{number}: `test` stands here; code of the product does not ask whether it is under "
                    "test: its one place is over the declaration of a module (`#[cfg(test)] mod tests;`), and a "
                    "test belongs in tests.rs"
                )
            for number in besides_declarations(code, condition_word):
                found.append(
                    f"{name}:{number}: a word that begins with `cfg` stands here; code of the product is the same in "
                    "every build: its one place is over the declaration of a module (`#[cfg(test)] mod tests;`)"
                )
            for number in code.found(either(debug_assertion)):
                found.append(
                    f"{name}:{number}: a word that begins with `debug_assert` stands here; such an assertion is in "
                    "one build and not in another, and code of the product is the same in every build"
                )
    return found + features_inside_the_workspace(manifests)
