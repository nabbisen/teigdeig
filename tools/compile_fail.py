#!/usr/bin/env python3
"""The examples that must not compile: that the compiler refuses each one,
and for the reason that it names (RFC 003, part C). A step of the `test`
gate.

An example is a file of `crates/testkit/examples/` with a line in the
manifest of that crate which asks for the feature `compile-fail`. Nothing
switches the feature on, so no build, lint or test compiles an example. It
begins with the code of the error that it expects and a phrase of its
message,

    //! code: E0451
    //! message: of struct `Statement` are private

and each line on which that error may stand ends with `//~ error`.

The step checks each example with the feature and reads what the compiler
says as data. It fails unless the example is refused, and every error that
is reported has the code, holds the phrase in its message and stands on
marked lines of the example. The compiler's closing line, which counts the
errors and has no code, is not an error of the example.

The step is first tried on small examples of its own, which the compiler is
given as it is given these (compile_fail_cases.py).

Usage:
    python3 -B tools/compile_fail.py
"""

from __future__ import annotations

import io
import json
import re
import subprocess
import sys
import tomllib
import unittest
from collections.abc import Callable
from pathlib import Path
from typing import NamedTuple

from tooling import ROOT, build_environment, heavy, say

PACKAGE = "teigdeig-testkit"
CRATE = "crates/testkit"
FEATURE = "compile-fail"
# The first two lines of an example, and the end of a line that may be refused.
HEADER = re.compile(r"//! code: (E\d{4})\n//! message: (\S.*)\n")
MARK = "//~ error"


class Expected(NamedTuple):
    code: str
    phrase: str
    lines: frozenset[int]


def note(message: str) -> None:
    say("compile-fail", message)


def listed(root: Path) -> tuple[list[str], list[str]]:
    """The examples that the step checks, and what is wrong with the list: a
    file and its line in the manifest go together."""
    manifest = tomllib.loads((root / CRATE / "Cargo.toml").read_text(encoding="utf-8"))
    names = [one["name"] for one in manifest.get("example", []) if FEATURE in one.get("required-features", [])]
    files = [path.stem for path in (root / CRATE / "examples").glob("*.rs")]
    found = [
        f"{CRATE}/examples/{name}.rs: no line of the manifest asks the feature `{FEATURE}` for it, so an ordinary "
        "build would compile it, and this step would not check it"
        for name in sorted(set(files) - set(names))
    ]
    found += [
        f"{CRATE}/Cargo.toml: the example {name} has no file {CRATE}/examples/{name}.rs"
        for name in sorted(set(names) - set(files))
    ]
    if not names:
        found += [f"{CRATE}/Cargo.toml: there is no example, and a step that checks nothing proves nothing"]
    return sorted(set(names) & set(files)), found


def expected(text: str) -> Expected | None:
    """What an example says that it expects, or None when it does not say."""
    header = HEADER.match(text)
    if header is None:
        return None
    marked = (number for number, line in enumerate(text.split("\n"), start=1) if line.endswith(MARK))
    return Expected(header[1], header[2].strip(), frozenset(marked))


def closing(message: dict) -> bool:
    """The compiler's last line, which counts the errors and has no code."""
    return not message.get("code") and message["message"].startswith("aborting due to")


def judge(name: str, text: str, messages: list[dict], succeeded: bool) -> tuple[list[str], int]:
    """What is wrong with what the compiler said about the example `text` in
    the file `name`, and the number of errors that are as it says."""
    wanted = expected(text)
    if wanted is None:
        return [f"{name}: does not begin with `//! code: E….` and `//! message: …`"], 0
    errors = [one for one in messages if one["level"].startswith("error") and not closing(one)]
    if not errors:
        if succeeded:
            return [f"{name}: compiles, and must not"], 0
        return [f"{name}: was not checked: the run failed and the compiler reported no error"], 0
    found: list[str] = []
    for error in errors:
        code = (error.get("code") or {}).get("code")
        places = [span for span in error["spans"] if span["is_primary"]]
        said = f"`{error['message']}`"
        if code != wanted.code:
            found.append(f"{name}: refused with {code or 'an error without a code'}, not {wanted.code}: {said}")
        elif wanted.phrase not in error["message"]:
            found.append(f"{name}: {code} does not say `{wanted.phrase}`: {said}")
        elif not places or any(s["file_name"] != name or s["line_start"] not in wanted.lines for s in places):
            where = ", ".join(f"{s['file_name']}:{s['line_start']}" for s in places) or "no place"
            found.append(f"{name}: {code} stands at {where}, and not only on lines that end with `{MARK}`")
    return found, len(errors) - len(found)


Run = Callable[[list[str], Path], "subprocess.CompletedProcess[str]"]


def guarded(command: list[str], root: Path) -> subprocess.CompletedProcess[str]:
    """Runs a build behind the guard for heavy runs, and keeps what it writes
    to its output."""
    return subprocess.run(
        heavy(command), cwd=root, env=build_environment(), stdout=subprocess.PIPE, text=True, check=False
    )


def check(root: Path, name: str, run: Run) -> tuple[list[str], str]:
    """Has the compiler check one example of the test kit: what is wrong, and
    what to say when nothing is. `run` is how a build is run."""
    file = f"{CRATE}/examples/{name}.rs"
    text = (root / file).read_text(encoding="utf-8")
    command = ["cargo", "check", "--locked", "-p", PACKAGE, "--features", FEATURE, "--example", name]
    done = run([*command, "--message-format=json"], root)
    lines = (json.loads(line) for line in done.stdout.split("\n") if line.startswith("{"))
    messages = [line["message"] for line in lines if line.get("reason") == "compiler-message"]
    found, held = judge(file, text, messages, done.returncode == 0)
    if found:
        print("".join(message["rendered"] for message in messages), file=sys.stderr)
        return found, ""
    return [], f"{name}: refused with {expected(text).code}; errors on its marked lines: {held}"


def step(root: Path, run: Run) -> tuple[list[str], list[str]]:
    """Checks every example of a tree: what is wrong, and what held."""
    names, found = listed(root)
    held = []
    for name in names:
        wrong, said = check(root, name, run)
        found += wrong
        if not wrong:
            held.append(said)
    return found, held


def main() -> int:
    # A check that cannot fail proves nothing.
    tried = unittest.TextTestRunner(stream=io.StringIO(), verbosity=0).run(
        unittest.defaultTestLoader.loadTestsFromName("compile_fail_cases")
    )
    for case, trace in [*tried.failures, *tried.errors]:
        note(f"a case of the step failed: {case.id()}")
        print(trace, file=sys.stderr)
    note(f"the step was tried on {tried.testsRun} cases of its own")
    holds = tried.wasSuccessful() and tried.testsRun > 0

    found, held = step(ROOT, guarded)
    for line in held + found:
        note(line)
    return 0 if holds and not found else 1


if __name__ == "__main__":
    sys.exit(main())
