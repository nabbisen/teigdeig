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

The source of the public Worker is checked as well: the only thing that it
asks its environment for is that bucket. This part reads text, not types,
so it is a net and not a proof; the proof is the configuration above, and
the `wasm` gate, which looks into the built module.
"""

from __future__ import annotations

import re
from pathlib import Path

from .common import ROOT, read_jsonc, relative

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

# Anything that is asked of a value named `env`, also across lines.
ASKED = re.compile(r"\benv\s*\.\s*([a-z_0-9]+)\s*(?:::\s*<[^>]*>\s*)?\(")
# The ways in which the runtime hands out anything but a bucket, whatever
# the value is called that is asked.
OTHER_BINDINGS = re.compile(
    r"\.\s*(get_binding|ai|analytics_engine|secret|var|object_var|kv|durable_object|dynamic_dispatcher"
    r"|service|queue|d1|assets|hyperdrive|secret_store|rate_limiter|send_email)\s*(?:::\s*<[^>]*>\s*)?\("
)


def stores(config: dict) -> set[str]:
    """The names of the bucket and the databases that a configuration binds."""
    buckets = {str(bucket.get("bucket_name")) for bucket in config.get("r2_buckets", [])}
    databases = {str(database.get("database_name")) for database in config.get("d1_databases", [])}
    return buckets | databases


def problems(root: Path = ROOT) -> list[str]:
    found: list[str] = []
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

    for path in sorted((root / "workers" / "delivery" / "src").rglob("*.rs")):
        text = path.read_text(encoding="utf-8")
        # By the place of the name that is asked for, so that a call which
        # both patterns find is reported once.
        asked: dict[int, str] = {}
        for match in ASKED.finditer(text):
            if match.group(1) != "bucket":
                asked[match.start(1)] = match.group(1)
        for match in OTHER_BINDINGS.finditer(text):
            asked[match.start(1)] = match.group(1)
        for start, method in sorted(asked.items()):
            line = text.count("\n", 0, start) + 1
            found.append(
                f"{relative(path, root)}:{line}: the public Worker asks for `{method}`; "
                "it may ask its environment for its bucket only"
            )
    return found
