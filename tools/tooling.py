"""What the tools of this repository share: where things are, which
versions are pinned, how a command is run and how the Workers are built.

Standard library only, so that the tools run wherever Python does.
"""

from __future__ import annotations

import gzip
import os
import shutil
import subprocess
import sys
import time
import tomllib
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
TOOLS = ROOT / ".tools"
WORKERS = ("delivery", "studio")
# No part of the product: the Worker that tries the adapters of the two in
# the local runtime (workers/probe). It is built for the `e2e` gate only.
PROBE = "probe"


def say(prefix: str, message: str) -> None:
    print(f"{prefix}: {message}", file=sys.stderr, flush=True)


class Tool(NamedTuple):
    crate: str
    version: str
    program: str


def pinned() -> dict[str, Tool]:
    """The pinned tools that cargo installs, by the name of their program."""
    with (ROOT / "tools" / "versions.toml").open("rb") as file:
        tables = tomllib.load(file)["cargo"]
    tools = (
        Tool(crate, table["version"], table.get("program", crate))
        for crate, table in tables.items()
    )
    return {tool.program: tool for tool in tools}


def version_of(executable: Path | str) -> str | None:
    """The version that a program reports, or None when it cannot be asked."""
    try:
        done = subprocess.run(
            [str(executable), "--version"], capture_output=True, text=True, timeout=30, check=False
        )
    except (OSError, subprocess.TimeoutExpired):
        return None
    words = done.stdout.split()
    return words[-1].removeprefix("v") if done.returncode == 0 and words else None


def find_tool(program: str) -> Path | None:
    """A tool in its pinned version: the one of this working copy first,
    then one on the search path. Another version is not the tool."""
    wanted = pinned()[program].version
    candidates = [TOOLS / "bin" / program]
    on_path = shutil.which(program)
    if on_path:
        candidates.append(Path(on_path))
    for candidate in candidates:
        if candidate.is_file() and version_of(candidate) == wanted:
            return candidate
    return None


def tool(program: str) -> str:
    """The path of a pinned tool, or the end of the run with advice."""
    found = find_tool(program)
    if found is None:
        wanted = pinned()[program].version
        say("tools", f"{program} {wanted} is not installed; run: python3 tools/dev.py setup")
        raise SystemExit(1)
    return str(found)


def build_environment() -> dict[str, str]:
    """The environment of a command that builds. Temporary files of a build
    stay in the working copy: a temporary directory in memory fills up."""
    environment = dict(os.environ)
    scratch = ROOT / "target" / "tmp"
    scratch.mkdir(parents=True, exist_ok=True)
    environment["TMPDIR"] = str(scratch)
    return environment


def heavy(command: list[str], timeout: int = 3600) -> list[str]:
    """A command behind the guard for heavy runs."""
    guard = [sys.executable, "-B", str(ROOT / "tools" / "heavy.py"), "--timeout", str(timeout), "--"]
    return guard + command


def run(command: list[str], cwd: Path = ROOT, env: dict[str, str] | None = None) -> tuple[int, float]:
    """Runs a command and returns its exit status and its duration."""
    started = time.monotonic()
    try:
        status = subprocess.run(command, cwd=cwd, env=env, check=False).returncode
    except FileNotFoundError:
        say("tools", f"cannot run {command[0]}: it is not installed")
        status = 127
    return status, time.monotonic() - started


def worker_module(worker: str) -> Path:
    """The WebAssembly module of a built Worker."""
    return ROOT / "workers" / worker / "build" / "index_bg.wasm"


def worker_sizes(worker: str) -> tuple[int, int]:
    """The size of a Worker's module in bytes: as it is, and compressed."""
    module = worker_module(worker).read_bytes()
    return len(module), len(gzip.compress(module, compresslevel=9, mtime=0))


def build_workers(workers: tuple[str, ...] = WORKERS) -> bool:
    """Builds Workers for release: both Workers of the product, unless
    others are named.

    The build downloads no program: it runs the pinned `wasm-bindgen` that
    was built from source, and it leaves the optimizer out, which would
    otherwise be downloaded and run unverified. What that costs in size is
    recorded on the validation page of the documentation.
    """
    environment = build_environment()
    environment["WASM_BINDGEN_BIN"] = tool("wasm-bindgen")
    command = [tool("worker-build"), "--release", "--no-opt", ".", "--locked"]
    for worker in workers:
        status, _ = run(heavy(command), cwd=ROOT / "workers" / worker, env=environment)
        if status != 0 or not worker_module(worker).is_file():
            say("tools", f"the Worker {worker} was not built")
            return False
    return True
