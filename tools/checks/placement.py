"""Where modules and tests live (the project's rules for Rust).

* A module `foo` is `src/foo.rs`, with its submodules in `src/foo/`. There
  is no `mod.rs`.
* Tests are apart from what they test: the tests of `src/foo.rs` are in
  `src/foo/tests.rs`, or in files under `src/foo/tests/` once that grows.
  A file of product code declares its tests (`#[cfg(test)] mod tests;`)
  and contains none.
"""

from __future__ import annotations

import re
from pathlib import Path

from .common import ROOT, relative, rust_sources

TEST_ATTRIBUTE = re.compile(r"^\s*#\[(tokio::)?test\b")
DECLARATION = re.compile(r"^\s*(pub(\([a-z]+\))?\s+)?mod\s+[a-z_0-9]+;")


def is_test_file(name: str) -> bool:
    """Whether a file, named from the root of the tree, is one of tests.
    The folders above the tree do not count: a working copy may be
    anywhere."""
    parts = name.split("/")
    return parts[-1] == "tests.rs" or "tests" in parts[:-1]


def problems(root: Path = ROOT) -> list[str]:
    found: list[str] = []
    for path in rust_sources(root):
        name = relative(path, root)
        if path.name == "mod.rs":
            found.append(f"{name}: a module is `foo.rs` beside `foo/`, not `foo/mod.rs`")
        lines = path.read_text(encoding="utf-8").split("\n")
        test_file = is_test_file(name)
        if path.name == "tests.rs" and not path.parent.with_suffix(".rs").is_file():
            found.append(f"{name}: there is no {relative(path.parent.with_suffix('.rs'), root)} that it tests")
        for number, line in enumerate(lines, start=1):
            if TEST_ATTRIBUTE.match(line) and not test_file:
                found.append(f"{name}:{number}: a test in a file of product code; it belongs in tests.rs")
            if line.strip() == "#[cfg(test)]" and not test_file:
                following = next((later for later in lines[number:] if later.strip()), "")
                if not DECLARATION.match(following):
                    found.append(
                        f"{name}:{number}: `#[cfg(test)]` is for declaring a module of tests "
                        "(`mod tests;`), not for code in this file"
                    )
    return found
