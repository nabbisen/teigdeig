#!/usr/bin/env python3
"""The developer's commands of teigdeig.

Usage:
    python3 tools/dev.py setup
        Install the pinned tools that are missing into this working copy
        (`.tools/` and `node_modules/`). Nothing is installed elsewhere.

    python3 tools/dev.py build
        Build both Workers, and the probe that the `e2e` gate asks.

    python3 tools/dev.py serve [--port PORT] [--no-build]
        Build both Workers and run them in the local runtime, with empty
        stores that live in memory.

    python3 tools/dev.py demo [--port PORT] [--no-build]
        The same, with a tenant, a site and one published entry to look at.

The default port is 8787. The runtime listens on this machine only.
Version 0.1.0 runs nowhere else: it has a sign-in for development only.
"""

from __future__ import annotations

import shutil
import signal
import subprocess
import sys

from runtime import Failed, Runtime
from tooling import PROBE, ROOT, TOOLS, WORKERS, build_environment, build_workers, find_tool, heavy, pinned, run, say

MIN_NODE = (22, 19)
DEFAULT_PORT = 8787


def note(message: str) -> None:
    say("dev", message)


def setup() -> int:
    for program in ("cargo", "node", "npm"):
        if shutil.which(program) is None:
            note(f"{program} is needed and was not found")
            return 1
    node = subprocess.run(["node", "--version"], capture_output=True, text=True, check=False)
    numbers = node.stdout.strip().removeprefix("v").split(".")
    if not all(n.isdigit() for n in numbers[:2]) or tuple(map(int, numbers[:2])) < MIN_NODE:
        note(f"node {MIN_NODE[0]}.{MIN_NODE[1]} or newer is needed; found {node.stdout.strip()}")
        return 1

    # The tools are built from source, in the versions that are pinned, with
    # the dependencies that their authors locked. Their build output stays
    # apart from the one of the workspace.
    environment = build_environment()
    environment["CARGO_TARGET_DIR"] = str(ROOT / "target" / "tools")
    # `worker-build` depends on a cryptography library that links a copy
    # installed on the machine when it finds one, and such a copy need not
    # be the one it expects: the link then fails. It builds its own instead.
    environment["AWS_LC_SYS_USE_SYSTEM"] = "0"
    for program, tool in pinned().items():
        if find_tool(program) is not None:
            note(f"{program} {tool.version} is there")
            continue
        note(f"installing {program} {tool.version} from source into .tools/")
        command = ["cargo", "install", tool.crate, "--version", tool.version, "--locked", "--root", str(TOOLS)]
        status, _ = run(heavy(command), env=environment)
        if status != 0 or find_tool(program) is None:
            note(f"{program} {tool.version} could not be installed")
            return 1

    # The local runtime: exactly the packages of the lock file. `.npmrc`
    # says that no script of a package is run.
    note("installing the packages of the local runtime into node_modules/")
    status, _ = run(["npm", "ci"])
    if status != 0:
        note("the packages of the local runtime could not be installed")
        return 1
    note("ready; the gates are: python3 tools/gate.py")
    return 0


def options(arguments: list[str]) -> tuple[int, bool] | None:
    port, build = DEFAULT_PORT, True
    rest = list(arguments)
    while rest:
        argument = rest.pop(0)
        if argument == "--no-build":
            build = False
        elif argument == "--port" and rest and rest[0].isdigit() and int(rest[0]) <= 65535:
            port = int(rest.pop(0))
        else:
            return None
    return port, build


def created(reply, what: str):
    if reply.status not in (200, 201):
        raise Failed(f"{what}: {reply.status} {reply.body[:300]!r}")
    return reply.json


def populate(runtime: Runtime) -> dict[str, str]:
    """Takes the shortest way from nothing to a published entry."""
    operator = runtime.operator
    owner = created(
        runtime.studio(operator, "POST", "/v0/principals", {"display_name": "Demo owner"}),
        "recording the owner",
    )["id"]
    tenant = created(
        runtime.studio(operator, "POST", "/v0/tenants", {"slug": "demo", "name": "Demo", "owner": owner}),
        "creating the tenant",
    )
    ids = {"tenant": tenant["tenant"]["id"], "site": tenant["site"]["id"], "owner": owner}
    created(
        runtime.studio(operator, "PUT", "/v0/hostnames/demo.localhost", {"tenant": ids["tenant"], "site": ids["site"]}),
        "binding the hostname",
    )
    home = f"/v0/tenants/{ids['tenant']}"
    entry = created(
        runtime.studio(
            owner,
            "POST",
            f"{home}/entries",
            {
                "schema": "article",
                "slug": "welcome",
                "fields": {"title": "Welcome", "body": "This entry was published by the demo."},
            },
        ),
        "writing the entry",
    )["entry"]["id"]
    created(runtime.studio(owner, "PUT", f"{home}/entries/{entry}/ready", {"revision": 1}), "marking it ready")
    publication = created(
        runtime.studio(owner, "POST", f"{home}/sites/{ids['site']}/publications", {"kind": "publish"}, key="demo"),
        "publishing",
    )
    if publication.get("state") != "published":
        raise Failed(f"the publication ended as {publication.get('state')}")
    return ids


def explain(runtime: Runtime, demo: dict[str, str] | None) -> None:
    base = f"http://127.0.0.1:{runtime.port}"
    studio = (
        f'curl -H "Host: {runtime.studio_host}" -H "Authorization: Bearer $TEIGDEIG_KEY" '
        '-H "Teigdeig-Principal: {principal}" '
    )
    lines = [
        "",
        f"teigdeig runs on this machine, port {runtime.port}. Nothing is kept: the stores live in memory.",
        "A request names the studio or a site by its Host header.",
        "",
        "To try it from another terminal, copy these lines there:",
        "",
        f"  export TEIGDEIG_URL={base}",
        f"  export TEIGDEIG_KEY={runtime.key}",
        f"  export TEIGDEIG_OPERATOR={runtime.operator}",
    ]
    if demo is not None:
        lines += [
            f"  export TEIGDEIG_OWNER={demo['owner']}",
            f"  export TEIGDEIG_TENANT={demo['tenant']}",
            f"  export TEIGDEIG_SITE={demo['site']}",
            "",
            "The site of the demo, as anybody:",
            '  curl -H "Host: demo.localhost" $TEIGDEIG_URL/content/v0/index.json',
            "",
            "The studio, as the owner of the demo's tenant:",
            "  " + studio.format(principal="$TEIGDEIG_OWNER") + "$TEIGDEIG_URL/v0/tenants/$TEIGDEIG_TENANT",
        ]
    else:
        lines += [
            "",
            "The studio, as the operator:",
            "  " + studio.format(principal="$TEIGDEIG_OPERATOR") + "$TEIGDEIG_URL/v0/me",
        ]
    lines += [
        "",
        "What to do next is in the documentation: docs/src/guide/quick-start.md",
        "Stop with Ctrl-C.",
        "",
    ]
    print("\n".join(lines), flush=True)


def interrupted(*_: object) -> None:
    raise KeyboardInterrupt


def serve(arguments: list[str], with_demo: bool) -> int:
    chosen = options(arguments)
    if chosen is None:
        print(__doc__, file=sys.stderr)
        return 2
    port, build = chosen
    # Being told to end is the same as Ctrl-C: the runtime is stopped first.
    signal.signal(signal.SIGTERM, interrupted)
    if build and not build_workers():
        return 1
    try:
        runtime = Runtime(port)
    except Failed as failure:
        note(str(failure))
        return 1
    try:
        explain(runtime, populate(runtime) if with_demo else None)
        runtime.process.wait()
    except Failed as failure:
        note(str(failure))
        return 1
    except KeyboardInterrupt:
        pass
    finally:
        runtime.stop()
    return 0


def main(arguments: list[str]) -> int:
    match arguments:
        case ["setup"]:
            return setup()
        case ["build"]:
            return 0 if build_workers((*WORKERS, PROBE)) else 1
        case ["serve", *rest]:
            return serve(rest, with_demo=False)
        case ["demo", *rest]:
            return serve(rest, with_demo=True)
        case _:
            print(__doc__, file=sys.stderr)
            return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
