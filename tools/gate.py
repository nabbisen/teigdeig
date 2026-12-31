#!/usr/bin/env python3
"""The gates of teigdeig: everything that must hold before a change is
pushed, in one command.

Usage:
    python3 tools/gate.py              run every gate, in order
    python3 tools/gate.py GATE...      run the gates that are named
    python3 tools/gate.py --list       say what the gates are

The gates:
    policy   the rules of the project that no compiler checks
    fmt      the code is formatted
    lint     the code has no warning, natively and for WebAssembly
    test     the tests pass, and what must not compile is refused
    docs     the book builds, its links lead somewhere, the API docs build
    deny     the dependencies have no known vulnerability, an accepted
             licence and a known source
    wasm     both Workers build, stay within their size and contain only
             what they should
    e2e      both Workers do the whole way in the local runtime, and their
             adapters keep the contracts of their ports there

Every gate runs even when an earlier one fails, so that one run shows all
there is to fix. The exit status is 0 when every gate holds. Commands that
build or test run behind the guard for heavy runs (tools/heavy.py).

Continuous integration runs this same command.
"""

from __future__ import annotations

import ast
import hashlib
import importlib
import io
import os
import subprocess
import sys
import time
import unittest
from collections.abc import Callable
from pathlib import Path

from checks import CHECKS
from tooling import (
    PROBE,
    ROOT,
    WORKERS,
    build_environment,
    build_workers,
    heavy,
    run,
    say,
    tool,
    worker_module,
    worker_sizes,
)

WASM = "wasm32-unknown-unknown"
# Every crate under workers/ is built for WebAssembly only: the two Workers,
# the adapters that they share with the probe, and the probe.
WASM_PACKAGES = [
    argument
    for folder in sorted((ROOT / "workers").iterdir())
    if (folder / "Cargo.toml").is_file()
    for argument in ("-p", f"teigdeig-worker-{folder.name}")
]

# The size that the module of a Worker may have, compressed, in bytes. A
# module that grows past it is looked at before the limit is raised: a
# small module starts fast and shows that nothing was linked by accident.
SIZE_BUDGET = {"delivery": 256 * 1024, "studio": 512 * 1024}

# Text that only the studio's code contains: SQL, the header of the
# sign-in, the names of its variables. The public Worker must not contain
# it, and the studio must: that the second holds shows that the first can
# fail.
STUDIO_ONLY = (b"INSERT INTO", b"SELECT ", b"teigdeig-principal", b"TEIGDEIG_")


def note(message: str) -> None:
    say("gate", message)


def commands(*steps: tuple[list[str], dict[str, str] | None]) -> bool:
    for command, environment in steps:
        status, _ = run(command, env=environment)
        if status != 0:
            return False
    return True


def policy() -> bool:
    # A check that cannot fail proves nothing. Each check is first tried on
    # small trees with one planted defect each (tools/checks/selftest.py).
    tried = unittest.TextTestRunner(stream=io.StringIO(), verbosity=0).run(
        unittest.defaultTestLoader.loadTestsFromName("checks.selftest")
    )
    for case, trace in [*tried.failures, *tried.errors]:
        note(f"policy: a case of the checks failed: {case.id()}")
        print(trace, file=sys.stderr)
    holds = tried.wasSuccessful() and tried.testsRun > 0
    note(f"policy: the checks were tried on {tried.testsRun} cases of their own")
    for name in CHECKS:
        found = importlib.import_module(f"checks.{name}").problems()
        for problem in found:
            note(f"policy/{name}: {problem}")
        holds = holds and not found
    return holds


def fmt() -> bool:
    return commands((["cargo", "fmt", "--all", "--check"], None))


def lint() -> bool:
    # The tools are checked too: they are code that everybody runs.
    holds = True
    for path in sorted((ROOT / "tools").rglob("*.py")):
        try:
            ast.parse(path.read_text(encoding="utf-8"), filename=str(path))
        except SyntaxError as error:
            note(f"lint: {path.relative_to(ROOT)}: {error}")
            holds = False
    environment = build_environment()
    return (
        commands(
            (["node", "--check", "tools/serve.mjs"], None),
            (heavy(["cargo", "clippy", "--locked", "--all-targets", "--", "-D", "warnings"]), environment),
            (
                heavy(["cargo", "clippy", "--locked", *WASM_PACKAGES, "--target", WASM, "--", "-D", "warnings"]),
                environment,
            ),
        )
        and holds
    )


def test() -> bool:
    holds = commands((heavy(["cargo", "test", "--locked"]), build_environment()))
    # The examples that must not compile, each refused for the reason that it
    # names. No test compiles them: a failure to compile is not a test.
    return commands(([sys.executable, "-B", "tools/compile_fail.py"], None)) and holds


def docs() -> bool:
    environment = build_environment()
    environment["RUSTDOCFLAGS"] = "-D warnings"
    # The link checker is found by the book's builder on the search path.
    checker = tool("mdbook-linkcheck2")
    book = dict(environment)
    book["PATH"] = f"{checker.rsplit('/', 1)[0]}:{book.get('PATH', '')}"
    holds = commands(([tool("mdbook"), "build", "docs"], book))
    if holds:
        # The builder checks that a linked page exists; whether the page has
        # the heading that a link names is read from what it built.
        missing = importlib.import_module("checks.anchors").problems()
        for problem in missing:
            note(f"docs: {problem}")
        holds = not missing
    document = ["cargo", "doc", "--locked", "--no-deps", "--document-private-items"]
    documented = commands(
        (heavy(document), environment),
        (heavy([*document, *WASM_PACKAGES, "--target", WASM]), environment),
    )
    return holds and documented


def deny() -> bool:
    return commands(([tool("cargo-deny"), "--locked", "check"], None))


BUILT = False


def built() -> bool:
    """Builds the Workers, and the probe, once for a run of the gates."""
    global BUILT
    BUILT = BUILT or build_workers((*WORKERS, PROBE))
    return BUILT


def places_of_this_machine() -> dict[str, bytes]:
    """The folders of this machine that a build reads from, by what they
    are: a module that names one of them says where, and by whom, it was
    built."""
    places = {"the home directory": Path.home(), "the working copy": ROOT}
    for variable in ("CARGO_HOME", "RUSTUP_HOME"):
        if os.environ.get(variable):
            places[f"the folder of {variable}"] = Path(os.environ[variable])
    return {what: str(place.resolve()).encode() for what, place in places.items()}


def wasm() -> bool:
    if not built():
        return False
    holds = True
    for worker in WORKERS:
        raw, compressed = worker_sizes(worker)
        budget = SIZE_BUDGET[worker]
        note(f"wasm: {worker}: {raw} bytes, {compressed} compressed (budget {budget})")
        if compressed > budget:
            note(f"wasm: {worker}: the module is larger than its budget")
            holds = False
    # A module says nothing about the machine that built it, so the same
    # sources give the same module everywhere. The digest is printed to be
    # compared with another build of the same commit.
    for worker in (*WORKERS, PROBE):
        module = worker_module(worker).read_bytes()
        note(f"wasm: {worker}: sha256 {hashlib.sha256(module).hexdigest()}")
        for what, place in places_of_this_machine().items():
            if place in module:
                note(f"wasm: {worker}: the module names {what} of the machine that built it")
                holds = False
    public = worker_module("delivery").read_bytes()
    studio = worker_module("studio").read_bytes()
    for text in STUDIO_ONLY:
        if text in public:
            note(f"wasm: the public Worker contains {text.decode()!r}, which only the studio has")
            holds = False
        if text not in studio:
            note(f"wasm: the studio does not contain {text.decode()!r}; the check above proves nothing")
            holds = False
    return holds


def e2e() -> bool:
    if not built():
        return False
    return commands(([sys.executable, "-B", "tools/e2e.py"], None))


GATES: dict[str, Callable[[], bool]] = {
    "policy": policy,
    "fmt": fmt,
    "lint": lint,
    "test": test,
    "docs": docs,
    "deny": deny,
    "wasm": wasm,
    "e2e": e2e,
}


def main(arguments: list[str]) -> int:
    if arguments == ["--list"]:
        print("\n".join(GATES))
        return 0
    chosen = arguments or list(GATES)
    unknown = [name for name in chosen if name not in GATES]
    if unknown:
        print(__doc__, file=sys.stderr)
        note(f"no such gate: {' '.join(unknown)}")
        return 2
    results: dict[str, tuple[bool, float]] = {}
    for name in chosen:
        note(f"{name} ...")
        started = time.monotonic()
        try:
            holds = GATES[name]()
        except SystemExit:
            holds = False
        except (OSError, subprocess.SubprocessError) as error:
            note(f"{name}: {error}")
            holds = False
        results[name] = (holds, time.monotonic() - started)
    note("")
    for name, (holds, seconds) in results.items():
        note(f"{'ok    ' if holds else 'FAILED'}  {name:<7} {seconds:7.1f} s")
    failed = [name for name, (holds, _) in results.items() if not holds]
    note("every gate holds" if not failed else f"failed: {' '.join(failed)}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
