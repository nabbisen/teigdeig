"""What each Worker may reach (decision records 0005, 0007 and 0014).

The public Worker has one binding, the bucket of published releases, and
nothing else: no database, no variable, no secret, no cache setting. The
studio has the two databases and the same bucket. Neither configuration
declares a variable: the environment, the hostnames of the studio and the
development key are given to the local runtime by the tool that starts it,
and to nothing else, so a deployment of the committed files refuses every
request.

The probe is no part of the product: it tries the adapters of the Workers
in the local runtime. It has a database and a bucket of its own, under
names that are none of the product's, so that nothing it does can reach
what the product stores; it runs no migration; and like the others it
declares no variable, so a deployment of its file answers nothing. It has
the compatibility date of the Workers, because what it shows is true of
them only under the same one.

A Worker has one configuration file. A second one, under any name that
begins with `wrangler.`, might be read by a deployment tool in place of the
file that is checked here.

The sources of the Workers, outside the adapters, are checked as well.
Where a source names a binding, after a point or after `::`, is listed, as
often as it is listed: the public Worker names its bucket once. The names
that open a database of the platform, and the names of every method of such
a database, never stand so. The lists of names were read from one version of
the runtime's crate, and the check fails when the tree builds with another,
until they were read again.
One more use is a change that somebody makes to this check. This part reads
words, not types, so it is a net and not a proof; the proof is the
configuration above, and the `wasm` gate, which looks into the built module.
(The method that runs SQL as text is held by the check `proofs`.)
"""

from __future__ import annotations

import re
import tomllib
from pathlib import Path

from .common import ROOT, Alternative, either, read_jsonc, relative, rust_sources, walk
from .rust import Code

PRODUCT = ("delivery", "studio")
PROBE = "probe"
ALLOWED_KEYS = {
    "delivery": {"name", "main", "compatibility_date", "r2_buckets"},
    "studio": {"name", "main", "compatibility_date", "r2_buckets", "d1_databases"},
    PROBE: {"name", "main", "compatibility_date", "r2_buckets", "d1_databases"},
}
BUCKET_BINDING = "PUBLISHED"
DATABASE_BINDINGS = {"REGISTRY", "TENANT_DATA"}
PROBE_BUCKET_BINDING = "PROBE_BUCKET"
PROBE_DATABASE_BINDING = "PROBE_DATABASE"
PLACEHOLDER_DATABASE = "00000000-0000-0000-0000-000000000000"

CONFIGURATIONS = {f"workers/{worker}/wrangler.jsonc" for worker in ALLOWED_KEYS}

# The version of the runtime's crate, `worker`, that `NEVER` and `NAMED` were
# read from: the methods of `Env` and of `D1Database`. Another may add one.
READ_FROM = "0.10.0"

# What comes before a name that is used as a method, or at the end of a path.
BEFORE = (
    Alternative(r"\.", 'fn open(env: &Env) { env.d1("REGISTRY"); }'),
    Alternative("::", 'fn open(env: &Env) { Env::d1(env, "REGISTRY"); }'),
)
# The names that open a database of the platform, and every method of such a
# database. No Worker writes one so: the adapters do.
NEVER = (
    Alternative("d1", 'fn open(env: &Env) { env.d1("REGISTRY"); }'),
    Alternative("get_binding", 'fn open(env: &Env) { env.get_binding::<D1Database>("REGISTRY"); }'),
    Alternative("prepare", 'fn run(database: &D1Database) { database.prepare("SELECT 1"); }'),
    Alternative("exec", 'fn run(database: &D1Database) { database.exec("SELECT 1"); }'),
    Alternative("batch", "fn run(database: &D1Database) { database.batch(statements); }"),
    Alternative("dump", "fn read(database: &D1Database) { database.dump(); }"),
    Alternative("with_session", "fn pin(database: &D1Database) { database.with_session(None); }"),
    Alternative(
        "with_session_constraint",
        "fn pin(database: &D1Database) { database.with_session_constraint(constraint); }",
    ),
)
# The names under which a binding is taken from the environment: the methods
# of the runtime, and `bound` of the adapters.
NAMED = tuple(
    Alternative(name, f'fn ask(env: &Env) {{ env.{name}("X"); }}')
    for name in (
        "bound",
        "bucket",
        "ai",
        "analytics_engine",
        "assets",
        "durable_object",
        "dynamic_dispatcher",
        "hyperdrive",
        "kv",
        "object_var",
        "queue",
        "rate_limiter",
        "secret",
        "secret_store",
        "send_email",
        "service",
        "var",
    )
)
# How often each file of a Worker names one of those, as the Workers are.
NAMINGS = {
    "workers/delivery/src/lib.rs": {"bucket": 1},
    "workers/probe/src/lib.rs": {"bound": 2, "bucket": 1, "var": 1},
    "workers/studio/src/lib.rs": {"var": 1},
    "workers/studio/src/platform.rs": {"bound": 3},
}
# Anything else that the public Worker asks of a value named `env`: a method
# that a later version of the runtime adds is in no list above.
ASKED = (Alternative(r" env \. (\w+) (?:\(|:: <)", 'fn ask(env: &Env) { env.something_new("X"); }'),)
KNOWN = frozenset(one.pattern for one in (*NEVER, *NAMED))


def stores(config: dict) -> set[str]:
    """The names of the bucket and the databases that a configuration binds."""
    buckets = {str(bucket.get("bucket_name")) for bucket in config.get("r2_buckets", [])}
    databases = {str(database.get("database_name")) for database in config.get("d1_databases", [])}
    return buckets | databases


def runtime(root: Path) -> list[str]:
    """Whether the tree builds with the version of the runtime that the
    lists of names were read from."""
    lock = root / "Cargo.lock"
    packages = tomllib.loads(lock.read_text(encoding="utf-8")).get("package", []) if lock.is_file() else []
    versions = sorted(str(package.get("version")) for package in packages if package.get("name") == "worker")
    if versions == [READ_FROM]:
        return []
    return [
        f"Cargo.lock: the tree builds with worker {' and '.join(versions) or '(none)'}, and the lists of names in "
        f"tools/checks/bindings.py were read from {READ_FROM}. Read the methods of `Env` (src/env.rs) and of "
        "`D1Database` (src/d1/mod.rs) of the new version again, bring `NEVER` and `NAMED` up to date, and then "
        "`READ_FROM`"
    ]


def sources(
    root: Path,
    before: tuple[Alternative, ...],
    never: tuple[Alternative, ...],
    named: tuple[Alternative, ...],
    namings: dict[str, dict[str, int]],
    asked: tuple[Alternative, ...],
) -> list[str]:
    """What is wrong with the sources of the Workers."""
    found: list[str] = []
    counted: dict[str, dict[str, list[int]]] = {}
    # A name that is followed by `::` stands in the middle of a path, unless
    # what follows are the types that a method is called with.
    stands = rf" {either(before)} ({either((*never, *named))}) (?!:: [^<])"
    for path in rust_sources(root):
        name = relative(path, root)
        parts = name.split("/")
        if parts[0] != "workers" or parts[1] == "adapters":
            continue
        code = Code(path.read_text(encoding="utf-8"))
        for match in re.finditer(stands, code.text):
            word, number = match[1], code.line(match.start() + 1)
            if re.fullmatch(either(never), word):
                found.append(
                    f"{name}:{number}: `{word}` stands after a point or `::` here; the adapters open "
                    "databases and statements, and no Worker does"
                )
            else:
                counted.setdefault(name, {}).setdefault(word, []).append(number)
        if parts[1] == "delivery":
            for match in re.finditer(either(asked), code.text):
                if match[1] not in KNOWN:
                    found.append(
                        f"{name}:{code.line(match.start() + 1)}: the public Worker asks for `{match[1]}`; "
                        "it may ask its environment for its bucket only"
                    )

    for name in sorted(set(counted) | set(namings)):
        listed = namings.get(name, {})
        for word in sorted(set(counted.get(name, {})) | set(listed)):
            lines = counted.get(name, {}).get(word, [])
            if len(lines) != listed.get(word, 0):
                found.append(
                    f"{name}: the number of times `{word}` stands after a point or `::` is {len(lines)} "
                    f"(lines {lines}), and the number listed is {listed.get(word, 0)}; one more or one fewer is "
                    "a change to tools/checks/bindings.py"
                )
    return found


def problems(
    root: Path = ROOT,
    before: tuple[Alternative, ...] = BEFORE,
    never: tuple[Alternative, ...] = NEVER,
    named: tuple[Alternative, ...] = NAMED,
    namings: dict[str, dict[str, int]] = NAMINGS,
    asked: tuple[Alternative, ...] = ASKED,
) -> list[str]:
    found: list[str] = []
    for path in walk(root)[0]:
        name = relative(path, root)
        if path.name.lower().startswith("wrangler.") and name not in CONFIGURATIONS:
            found.append(
                f"{name}: a Worker has one configuration file, workers/NAME/wrangler.jsonc, "
                "and this is another"
            )
    configs = {}
    for worker, allowed in ALLOWED_KEYS.items():
        path = root / "workers" / worker / "wrangler.jsonc"
        try:
            config = read_jsonc(path)
        except (OSError, ValueError) as error:
            found.append(f"{relative(path, root)}: cannot be read: {error}")
            continue
        configs[worker] = config
        for key in sorted(set(config) - allowed):
            found.append(f"{relative(path, root)}: the setting {key} is not allowed for this Worker")
        buckets = [bucket.get("binding") for bucket in config.get("r2_buckets", [])]
        binding = PROBE_BUCKET_BINDING if worker == PROBE else BUCKET_BINDING
        if buckets != [binding]:
            found.append(f"{relative(path, root)}: the buckets must be exactly [{binding}], found {buckets}")

    studio = configs.get("studio", {})
    databases = sorted(str(database.get("binding")) for database in studio.get("d1_databases", []))
    if studio and databases != sorted(DATABASE_BINDINGS):
        found.append(f"workers/studio/wrangler.jsonc: the databases must be {sorted(DATABASE_BINDINGS)}")
    for database in studio.get("d1_databases", []):
        if database.get("database_id") != PLACEHOLDER_DATABASE:
            found.append(
                "workers/studio/wrangler.jsonc: the identifier of a real database is not committed "
                f"({database.get('binding')})"
            )
        directory = root / "workers" / "studio" / str(database.get("migrations_dir", ""))
        if not any(directory.glob("*.sql")):
            found.append(f"workers/studio/wrangler.jsonc: {database.get('binding')} names no migrations")

    probe = configs.get(PROBE, {})
    databases = [str(database.get("binding")) for database in probe.get("d1_databases", [])]
    if probe and databases != [PROBE_DATABASE_BINDING]:
        found.append(
            f"workers/probe/wrangler.jsonc: the databases must be exactly [{PROBE_DATABASE_BINDING}], found {databases}"
        )
    for database in probe.get("d1_databases", []):
        if database.get("database_id") != PLACEHOLDER_DATABASE:
            found.append(
                "workers/probe/wrangler.jsonc: the identifier of a real database is not committed "
                f"({database.get('binding')})"
            )
        if "migrations_dir" in database:
            found.append(
                "workers/probe/wrangler.jsonc: the probe makes the tables that it needs and runs no migration "
                f"({database.get('binding')})"
            )
    product = set().union(*(stores(configs[worker]) for worker in PRODUCT if worker in configs))
    for store in sorted(stores(probe) & product):
        found.append(f"workers/probe/wrangler.jsonc: the probe names a store of the product ({store})")

    if len(configs) == len(ALLOWED_KEYS):
        dates = {config.get("compatibility_date") for config in configs.values()}
        if len(dates) != 1:
            found.append("workers/*/wrangler.jsonc: the Workers have different compatibility dates")
    if all(worker in configs for worker in PRODUCT):
        names = {
            configs[worker]["r2_buckets"][0].get("bucket_name")
            for worker in PRODUCT
            if configs[worker].get("r2_buckets")
        }
        if len(names) != 1:
            found.append("workers/*/wrangler.jsonc: the Workers name different buckets")

    found += runtime(root)
    found += sources(root, before, never, named, namings, asked)
    return found
