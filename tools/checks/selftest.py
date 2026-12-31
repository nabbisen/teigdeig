"""The checks, checked.

A check that cannot fail proves nothing. For every check there is a small
tree here that keeps its rule, and for every part of the rule a defect that
is planted into that tree. The tree as it is must be reported clean; each
defect must be reported, and nothing else with it.

The `policy` gate runs these before it runs the checks on the working
copy. To run them alone, from the root of the repository:

    python3 -B -m unittest tools/checks/selftest.py

What is planted here is spelled in parts where it would otherwise be found
by the check `content` in this very file.
"""

from __future__ import annotations

import copy
import hashlib
import json
import tempfile
import unittest
from pathlib import Path

from . import anchors, bindings, book, content, layers, placement, proofs, release, rfcs, versions, workflows
from .common import ROOT

COMMIT = "0123456789abcdef0123456789abcdef01234567"


class Planted(unittest.TestCase):
    """A tree to plant defects into. It lives in the working copy, where
    builds keep their scratch files, and is removed after each case."""

    def setUp(self) -> None:
        scratch = ROOT / "target" / "tmp"
        scratch.mkdir(parents=True, exist_ok=True)
        directory = tempfile.TemporaryDirectory(dir=scratch, prefix="selftest-")
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.write(self.tree())

    def tree(self) -> dict[str, str]:
        """The files of a tree that keeps the rule."""
        return {}

    def write(self, files: dict[str, str | bytes]) -> None:
        for name, text in files.items():
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            if isinstance(text, bytes):
                path.write_bytes(text)
            else:
                path.write_text(text, encoding="utf-8")

    def change(self, name: str, old: str, new: str) -> None:
        """Replaces a text that the file is known to contain."""
        path = self.root / name
        text = path.read_text(encoding="utf-8")
        self.assertIn(old, text, f"{name} does not contain what the case wants to change")
        path.write_text(text.replace(old, new), encoding="utf-8")

    def remove(self, name: str) -> None:
        (self.root / name).unlink()

    def reports(self, found: list[str], *expected: str) -> None:
        """Each expected text is in a report of its own, and nothing else
        is reported."""
        remaining = list(found)
        for text in expected:
            match = next((line for line in remaining if text in line), None)
            self.assertIsNotNone(match, f"nothing reports {text!r}; reported: {found}")
            remaining.remove(match)
        self.assertEqual(remaining, [], "more is reported than was planted")


class Layers(unittest.TestCase):
    """The lists of dependencies. The judgement is tried on what
    `cargo metadata` would say; the command itself runs on the working
    copy."""

    def setUp(self) -> None:
        self.packages = {
            name: {
                "name": name,
                "dependencies": [
                    {"name": dependency, "kind": None if kind == "normal" else kind}
                    for kind, names in kinds.items()
                    for dependency in sorted(names)
                ],
            }
            for name, kinds in copy.deepcopy(layers.EXPECTED).items()
        }

    def depend(self, crate: str, dependency: str, kind: str | None = None) -> None:
        self.packages[crate]["dependencies"].append({"name": dependency, "kind": kind})

    def drop(self, crate: str, dependency: str) -> None:
        kept = [d for d in self.packages[crate]["dependencies"] if d["name"] != dependency]
        self.assertNotEqual(kept, self.packages[crate]["dependencies"])
        self.packages[crate]["dependencies"] = kept

    def reports(self, *expected: str) -> None:
        Planted.reports(self, layers.judge(self.packages), *expected)  # type: ignore[arg-type]

    def test_the_lists_as_they_are_hold(self) -> None:
        self.reports()

    def test_a_new_dependency_is_refused(self) -> None:
        self.depend("teigdeig-core", "reqwest")
        self.reports("teigdeig-core: depends on reqwest (normal), which its list does not allow")

    def test_a_list_that_names_what_is_gone_is_refused(self) -> None:
        self.drop("teigdeig-core", "sha2")
        self.reports("teigdeig-core: its list names sha2 (normal), which it does not depend on")

    def test_a_dependency_of_tests_is_not_one_of_the_product(self) -> None:
        self.drop("teigdeig-testkit", "serde_json")
        self.depend("teigdeig-testkit", "serde_json")
        self.reports(
            "teigdeig-testkit: depends on serde_json (normal)",
            "teigdeig-testkit: its list names serde_json (dev)",
        )

    def test_a_build_dependency_is_refused(self) -> None:
        self.depend("teigdeig-app", "cc", "build")
        self.reports("teigdeig-app: build dependencies are not expected: ['cc']")

    def test_a_crate_without_a_list_is_refused(self) -> None:
        self.packages["teigdeig-extra"] = {"name": "teigdeig-extra", "dependencies": []}
        self.reports("teigdeig-extra: the crate has no list of dependencies")

    def test_a_list_without_a_crate_is_refused(self) -> None:
        del self.packages["teigdeig-api"]
        self.reports("teigdeig-api: the crate is listed in tools/checks/layers.py and does not exist")

    def test_the_public_worker_must_not_reach_the_studio_through_another_crate(self) -> None:
        self.depend("teigdeig-delivery", "teigdeig-app")
        self.reports(
            "teigdeig-delivery: depends on teigdeig-app (normal), which its list does not allow",
            "teigdeig-worker-delivery: the public Worker reaches teigdeig-app",
        )

    def test_the_public_worker_must_not_reach_a_database_engine(self) -> None:
        self.depend("teigdeig-core", "rusqlite")
        self.reports(
            "teigdeig-core: depends on rusqlite (normal), which its list does not allow",
            "teigdeig-worker-delivery: the public Worker reaches rusqlite",
        )

    def test_the_public_worker_must_not_reach_the_adapters_that_write(self) -> None:
        self.depend("teigdeig-worker-delivery", "teigdeig-worker-adapters")
        self.reports(
            "teigdeig-worker-delivery: depends on teigdeig-worker-adapters (normal), which its list does not allow",
            "teigdeig-worker-delivery: the public Worker reaches teigdeig-worker-adapters",
            "teigdeig-worker-delivery: the public Worker reaches teigdeig-app",
        )

    def test_the_product_does_not_depend_on_what_exists_for_tests(self) -> None:
        self.depend("teigdeig-worker-studio", "teigdeig-port-contracts")
        self.reports(
            "teigdeig-worker-studio: depends on teigdeig-port-contracts (normal), which its list does not allow",
            "teigdeig-worker-studio: depends on teigdeig-port-contracts, which exists for tests",
        )

    def test_a_list_that_allows_the_test_kit_in_the_product_is_still_refused(self) -> None:
        self.depend("teigdeig-api", "teigdeig-testkit", "dev")
        layers.EXPECTED["teigdeig-api"]["dev"].add("teigdeig-testkit")
        self.addCleanup(layers.EXPECTED["teigdeig-api"]["dev"].discard, "teigdeig-testkit")
        self.reports("teigdeig-api: depends on teigdeig-testkit, which exists for tests")

    def test_nothing_depends_on_the_probe(self) -> None:
        self.depend("teigdeig-testkit", "teigdeig-worker-probe")
        self.reports(
            "teigdeig-testkit: depends on teigdeig-worker-probe (normal), which its list does not allow",
            "teigdeig-testkit: depends on teigdeig-worker-probe, which exists for tests",
        )


class Proofs(Planted):
    def tree(self) -> dict[str, str]:
        return {
            "crates/core/src/authz.rs": "pub fn authorize() {}\npub fn authorize_operator() {}\n",
            "crates/core/src/authz/tests.rs": "fn proves() {\n    authorize();\n    authorize_operator();\n}\n",
            "crates/app/src/control.rs": "use teigdeig_core::authz::authorize;\nfn open() {\n    authorize();\n}\n",
            "crates/app/src/authoring.rs": "/// Takes what [`authorize`] made.\n// authorize_operator, execute_text\nfn save() {}\n",
            "crates/app/src/authoring/tests.rs": "fn saves() {\n    authorize();\n}\n",
            "crates/api/src/sign_in.rs": "fn sign_in() {\n    authorize_operator();\n}\n",
            "crates/api/src/handlers.rs": "fn dispatch() {\n    let authorized = reauthorize();\n}\n",
            "crates/testkit/src/fixture.rs": "fn stage() {\n    authorize_operator();\n    authorize();\n}\n",
            "workers/adapters/src/database.rs": "impl Database {\n    pub async fn execute_text(&self) {}\n}\n",
            "workers/probe/src/stores.rs": "fn ask(database: &Database) {\n    database.execute_text();\n}\n",
            "workers/studio/src/platform.rs": "fn registry() {}\n",
        }

    def reports(self, *expected: str) -> None:  # type: ignore[override]
        super().reports(proofs.problems(self.root), *expected)

    def test_the_tree_as_it_is_holds(self) -> None:
        self.reports()

    def test_access_to_a_tenant_is_proved_in_one_place(self) -> None:
        self.change("crates/api/src/handlers.rs", "reauthorize()", "authorize()")
        self.reports("crates/api/src/handlers.rs:2: `authorize` is named here; the proof of access to a tenant")

    def test_a_use_case_does_not_prove_access_for_itself(self) -> None:
        self.change("crates/app/src/authoring.rs", "fn save() {}", "fn save() {\n    teigdeig_core::authz::authorize();\n}")
        self.reports("crates/app/src/authoring.rs:4: `authorize` is named here")

    def test_a_name_that_comes_in_under_another_is_found(self) -> None:
        self.write({"crates/api/src/handlers.rs": "use teigdeig_core::authz::authorize as open;\nfn dispatch() {\n    open();\n}\n"})
        self.reports("crates/api/src/handlers.rs:1: `authorize` is named here")

    def test_the_operator_is_proved_where_a_request_signs_in(self) -> None:
        self.change("workers/studio/src/platform.rs", "fn registry() {}", "fn registry() {\n    authorize_operator();\n}")
        self.reports("workers/studio/src/platform.rs:2: `authorize_operator` is named here; the proof of the operator")

    def test_the_studio_runs_no_sql_of_its_own(self) -> None:
        self.change("workers/studio/src/platform.rs", "fn registry() {}", "fn registry(database: &Database) {\n    database\n        .execute_text();\n}")
        self.reports("workers/studio/src/platform.rs:3: `execute_text` is named here; the product runs statements of the catalogue")

    def test_tests_of_the_product_run_no_sql_through_the_adapter_either(self) -> None:
        self.write({"workers/studio/src/platform/tests.rs": "fn it_runs() {\n    execute_text();\n}\n"})
        self.reports("workers/studio/src/platform/tests.rs:2: `execute_text` is named here")

    def test_the_test_kit_does_not_reach_past_the_catalogue_of_the_adapter(self) -> None:
        self.change("crates/testkit/src/fixture.rs", "    authorize();\n", "    authorize();\n    database.execute_text();\n")
        self.reports("crates/testkit/src/fixture.rs:4: `execute_text` is named here")


class Bindings(Planted):
    PLACEHOLDER = bindings.PLACEHOLDER_DATABASE

    @staticmethod
    def config(worker: str) -> dict:
        described: dict = {
            "name": f"teigdeig-{worker}",
            "main": "build/worker/shim.mjs",
            "compatibility_date": "2026-12-01",
            "r2_buckets": [{"binding": "PUBLISHED", "bucket_name": "teigdeig-published"}],
        }
        if worker == "probe":
            described["r2_buckets"] = [{"binding": "PROBE_BUCKET", "bucket_name": "teigdeig-probe"}]
            described["d1_databases"] = [
                {"binding": "PROBE_DATABASE", "database_name": "teigdeig-probe", "database_id": Bindings.PLACEHOLDER}
            ]
        if worker == "studio":
            described["d1_databases"] = [
                {
                    "binding": binding,
                    "database_name": f"teigdeig-{folder}",
                    "database_id": Bindings.PLACEHOLDER,
                    "migrations_dir": f"../../migrations/{folder}",
                }
                for binding, folder in (("REGISTRY", "registry"), ("TENANT_DATA", "tenant-data"))
            ]
        return described

    def tree(self) -> dict[str, str]:
        return {
            "workers/delivery/wrangler.jsonc": "// What the public Worker may reach.\n"
            + json.dumps(self.config("delivery"), indent=2),
            "workers/studio/wrangler.jsonc": json.dumps(self.config("studio"), indent=2),
            "workers/probe/wrangler.jsonc": json.dumps(self.config("probe"), indent=2),
            "migrations/registry/0001_registry.sql": "CREATE TABLE a (b TEXT);\n",
            "migrations/tenant-data/0001_content.sql": "CREATE TABLE c (d TEXT);\n",
            "workers/delivery/src/lib.rs": "fn fetch(env: Env) {\n    let bucket = env.bucket(PUBLISHED);\n}\n",
        }

    def configure(self, worker: str, change) -> None:
        described = self.config(worker)
        change(described)
        self.write({f"workers/{worker}/wrangler.jsonc": json.dumps(described, indent=2)})

    def reports(self, *expected: str) -> None:  # type: ignore[override]
        super().reports(bindings.problems(self.root), *expected)

    def test_the_tree_as_it_is_holds(self) -> None:
        self.reports()

    def test_the_public_worker_gets_no_variable(self) -> None:
        self.configure("delivery", lambda c: c.update(vars={"ENVIRONMENT": "development"}))
        self.reports("workers/delivery/wrangler.jsonc: the setting vars is not allowed for this Worker")

    def test_the_public_worker_gets_no_database(self) -> None:
        self.configure("delivery", lambda c: c.update(d1_databases=self.config("studio")["d1_databases"]))
        self.reports("workers/delivery/wrangler.jsonc: the setting d1_databases is not allowed")

    def test_the_studio_gets_no_variable_either(self) -> None:
        self.configure("studio", lambda c: c.update(vars={"TEIGDEIG_DEV_KEY": "x"}))
        self.reports("workers/studio/wrangler.jsonc: the setting vars is not allowed for this Worker")

    def test_a_second_bucket_is_refused(self) -> None:
        self.configure("delivery", lambda c: c["r2_buckets"].append({"binding": "OTHER", "bucket_name": "x"}))
        self.reports("workers/delivery/wrangler.jsonc: the buckets must be exactly [PUBLISHED]")

    def test_the_studio_has_exactly_its_two_databases(self) -> None:
        self.configure("studio", lambda c: c["d1_databases"].pop())
        self.reports("workers/studio/wrangler.jsonc: the databases must be ['REGISTRY', 'TENANT_DATA']")

    def test_a_database_bound_twice_is_refused(self) -> None:
        self.configure("studio", lambda c: c["d1_databases"].append(dict(c["d1_databases"][0])))
        self.reports("workers/studio/wrangler.jsonc: the databases must be ['REGISTRY', 'TENANT_DATA']")

    def test_the_identifier_of_a_real_database_is_refused(self) -> None:
        def real(described: dict) -> None:
            described["d1_databases"][0]["database_id"] = "5b1a8a0c-3c1f-4c0e-9d2a-7f0f6f1c2d3e"

        self.configure("studio", real)
        self.reports("the identifier of a real database is not committed (REGISTRY)")

    def test_a_database_without_migrations_is_refused(self) -> None:
        self.remove("migrations/tenant-data/0001_content.sql")
        self.reports("workers/studio/wrangler.jsonc: TENANT_DATA names no migrations")

    def test_the_workers_share_one_compatibility_date(self) -> None:
        self.configure("studio", lambda c: c.update(compatibility_date="2027-01-01"))
        self.reports("the Workers have different compatibility dates")

    def test_the_workers_share_one_bucket(self) -> None:
        self.configure("studio", lambda c: c["r2_buckets"][0].update(bucket_name="another"))
        self.reports("the Workers name different buckets")

    def test_a_configuration_that_cannot_be_read_is_refused(self) -> None:
        self.write({"workers/delivery/wrangler.jsonc": "{ not json"})
        self.reports("workers/delivery/wrangler.jsonc: cannot be read")

    def test_the_probe_gets_no_variable(self) -> None:
        self.configure("probe", lambda c: c.update(vars={"TEIGDEIG_ENVIRONMENT": "development"}))
        self.reports("workers/probe/wrangler.jsonc: the setting vars is not allowed for this Worker")

    def test_the_probe_is_not_bound_to_the_bucket_of_the_product(self) -> None:
        self.configure("probe", lambda c: c["r2_buckets"][0].update(binding="PUBLISHED"))
        self.reports("workers/probe/wrangler.jsonc: the buckets must be exactly [PROBE_BUCKET], found ['PUBLISHED']")

    def test_the_probe_names_no_bucket_of_the_product(self) -> None:
        self.configure("probe", lambda c: c["r2_buckets"][0].update(bucket_name="teigdeig-published"))
        self.reports("workers/probe/wrangler.jsonc: the probe names a store of the product (teigdeig-published)")

    def test_the_probe_names_no_database_of_the_product(self) -> None:
        self.configure("probe", lambda c: c["d1_databases"][0].update(database_name="teigdeig-registry"))
        self.reports("workers/probe/wrangler.jsonc: the probe names a store of the product (teigdeig-registry)")

    def test_the_probe_has_one_database_of_its_own(self) -> None:
        self.configure("probe", lambda c: c["d1_databases"][0].update(binding="REGISTRY"))
        self.reports("workers/probe/wrangler.jsonc: the databases must be exactly [PROBE_DATABASE], found ['REGISTRY']")

    def test_the_probe_runs_no_migration(self) -> None:
        self.configure("probe", lambda c: c["d1_databases"][0].update(migrations_dir="../../migrations/registry"))
        self.reports("workers/probe/wrangler.jsonc: the probe makes the tables that it needs and runs no migration")

    def test_the_identifier_of_a_real_database_of_the_probe_is_refused(self) -> None:
        self.configure(
            "probe", lambda c: c["d1_databases"][0].update(database_id="5b1a8a0c-3c1f-4c0e-9d2a-7f0f6f1c2d3e")
        )
        self.reports("workers/probe/wrangler.jsonc: the identifier of a real database is not committed (PROBE_DATABASE)")

    def test_the_probe_runs_under_the_compatibility_date_of_the_workers(self) -> None:
        self.configure("probe", lambda c: c.update(compatibility_date="2027-01-01"))
        self.reports("the Workers have different compatibility dates")

    def test_the_public_worker_asks_for_nothing_but_its_bucket(self) -> None:
        self.change("workers/delivery/src/lib.rs", "}\n", '    let database = env.d1("REGISTRY");\n}\n')
        self.reports("workers/delivery/src/lib.rs:3: the public Worker asks for `d1`")

    def test_asking_across_lines_is_found(self) -> None:
        self.change("workers/delivery/src/lib.rs", "}\n", '    let key = env\n        .secret("KEY");\n}\n')
        self.reports("workers/delivery/src/lib.rs:4: the public Worker asks for `secret`")

    def test_asking_under_another_name_is_found(self) -> None:
        self.change("workers/delivery/src/lib.rs", "}\n", '    let e = &env;\n    e.var("ENVIRONMENT");\n}\n')
        self.reports("workers/delivery/src/lib.rs:4: the public Worker asks for `var`")

    def test_asking_for_a_binding_by_type_is_found(self) -> None:
        self.change("workers/delivery/src/lib.rs", "}\n", '    env.get_binding::<D1Database>("REGISTRY");\n}\n')
        self.reports("workers/delivery/src/lib.rs:3: the public Worker asks for `get_binding`")


class Placement(Planted):
    def tree(self) -> dict[str, str]:
        return {
            "crates/core/src/lib.rs": "pub mod slug;\n",
            "crates/core/src/slug.rs": "pub fn parse() {}\n\n#[cfg(test)]\nmod tests;\n",
            "crates/core/src/slug/tests.rs": "#[test]\nfn it_parses() {}\n",
            "crates/core/src/slug/tests/long.rs": "#[test]\nfn it_parses_long_ones() {}\n",
            "workers/studio/src/lib.rs": "pub fn fetch() {}\n",
        }

    def reports(self, *expected: str) -> None:  # type: ignore[override]
        super().reports(placement.problems(self.root), *expected)

    def test_the_tree_as_it_is_holds(self) -> None:
        self.reports()

    def test_a_mod_rs_is_refused(self) -> None:
        self.write({"crates/core/src/id/mod.rs": "pub fn parse() {}\n"})
        self.reports("crates/core/src/id/mod.rs: a module is `foo.rs` beside `foo/`")

    def test_a_test_in_product_code_is_refused(self) -> None:
        self.write({"crates/core/src/lib.rs": "pub mod slug;\n\n#[test]\nfn it_works() {}\n"})
        self.reports("crates/core/src/lib.rs:3: a test in a file of product code")

    def test_an_asynchronous_test_in_a_worker_is_refused(self) -> None:
        self.write({"workers/studio/src/lib.rs": "#[tokio::test]\nasync fn it_works() {}\n"})
        self.reports("workers/studio/src/lib.rs:1: a test in a file of product code")

    def test_a_module_of_tests_inside_product_code_is_refused(self) -> None:
        self.write({"crates/core/src/slug.rs": "#[cfg(test)]\nmod tests {\n    #[test]\n    fn it_parses() {}\n}\n"})
        self.reports(
            "crates/core/src/slug.rs:1: `#[cfg(test)]` is for declaring a module of tests",
            "crates/core/src/slug.rs:3: a test in a file of product code",
        )

    def test_code_that_exists_for_tests_only_is_refused(self) -> None:
        self.write({"crates/core/src/slug.rs": "#[cfg(test)]\npub fn helper() {}\n\n#[cfg(test)]\nmod tests;\n"})
        self.reports("crates/core/src/slug.rs:1: `#[cfg(test)]` is for declaring a module of tests")

    def test_tests_of_nothing_are_refused(self) -> None:
        self.write({"crates/core/src/id/tests.rs": "#[test]\nfn it_parses() {}\n"})
        self.reports("crates/core/src/id/tests.rs: there is no crates/core/src/id.rs that it tests")

    def test_a_working_copy_inside_a_folder_named_tests_is_still_checked(self) -> None:
        inside = self.root / "tests" / "copy"
        (inside / "crates/core/src").mkdir(parents=True)
        (inside / "crates/core/src/lib.rs").write_text("#[test]\nfn it_works() {}\n", encoding="utf-8")
        Planted.reports(self, placement.problems(inside), "crates/core/src/lib.rs:1: a test in a file of product code")


class Versions(Planted):
    def tree(self) -> dict[str, str]:
        return {
            "tools/versions.toml": (
                '[cargo.worker-build]\nversion = "0.10.0"\n\n'
                '[cargo.wasm-bindgen-cli]\nversion = "0.2.131"\nprogram = "wasm-bindgen"\n\n'
                '[cargo.mdbook]\nversion = "0.5.4"\n'
            ),
            "Cargo.lock": (
                'version = 4\n\n[[package]]\nname = "worker"\nversion = "0.10.0"\n\n'
                '[[package]]\nname = "wasm-bindgen"\nversion = "0.2.131"\n'
            ),
            "package.json": json.dumps({"private": True, "devDependencies": {"miniflare": "5.20261217.1"}}),
            "package-lock.json": json.dumps({"packages": {"node_modules/miniflare": {"version": "5.20261217.1"}}}),
        }

    def reports(self, *expected: str) -> None:  # type: ignore[override]
        super().reports(versions.problems(self.root), *expected)

    def test_the_tree_as_it_is_holds(self) -> None:
        self.reports()

    def test_the_builder_must_be_the_version_of_its_crate(self) -> None:
        self.change("Cargo.lock", 'name = "worker"\nversion = "0.10.0"', 'name = "worker"\nversion = "0.10.1"')
        self.reports("worker-build is 0.10.0, and Cargo.lock has worker ['0.10.1']")

    def test_two_versions_of_the_paired_crate_are_refused(self) -> None:
        self.change("Cargo.lock", "version = 4\n", 'version = 4\n\n[[package]]\nname = "wasm-bindgen"\nversion = "0.2.100"\n')
        self.reports("wasm-bindgen-cli is 0.2.131, and Cargo.lock has wasm-bindgen ['0.2.100', '0.2.131']")

    def test_a_tool_needs_one_exact_version(self) -> None:
        self.change("tools/versions.toml", 'version = "0.5.4"', 'version = "0.5"')
        self.reports("tools/versions.toml: mdbook needs one exact version")

    def test_the_local_runtime_is_not_a_dependency_of_the_product(self) -> None:
        self.write({"package.json": json.dumps({"dependencies": {"miniflare": "5.20261217.1"}})})
        self.reports("package.json: the local runtime is a development dependency")

    def test_a_range_of_versions_is_refused(self) -> None:
        self.change("package.json", '"5.20261217.1"', '"^5.20261217.1"')
        self.reports("package.json: miniflare must be one exact version that the lock file has")

    def test_a_lock_file_with_another_version_is_refused(self) -> None:
        self.change("package-lock.json", "5.20261217.1", "5.20261218.0")
        self.reports("package.json: miniflare must be one exact version that the lock file has")


class Release(Planted):
    MIGRATION = "create table t (id);\n"
    SCHEMA = "schema: article\nversion: 1\n"

    def tree(self) -> dict[str, str]:
        return {
            "Cargo.toml": '[workspace]\nmembers = ["crates/*", "workers/*"]\n\n[workspace.package]\nversion = "0.10.0"\n',
            "crates/core/Cargo.toml": '[package]\nname = "core"\nversion.workspace = true\n',
            "workers/studio/Cargo.toml": '[package]\nname = "studio"\nversion.workspace = true\n',
            "CHANGELOG.md": (
                "# Changelog\n\n## Unreleased\n\nNothing yet.\n\n## 0.10.0 — 2027-05-01\n\nTenth.\n\n"
                "## 0.9.0 — 2027-04-01\n\nNinth.\n\n### Known limits\n\n## 0.1.0 — 2026-12-31\n\nFirst.\n"
            ),
            "migrations/registry/0001_registry.sql": self.MIGRATION,
            "schemas/article-1.txt": self.SCHEMA,
            "crates/core/src/content.rs": (
                'pub const STARTER_PACK: &[Schema] = &[Schema {\n'
                '    id: "article",\n'
                '    version: 1,\n'
                '    fields: &[],\n'
                '}];\n'
            ),
            "crates/core/src/render.rs": (
                'pub const INDEX_FORMAT: &str = "teigdeig.content-index/0";\n'
                'pub const INDEX_PATH: &str = "/content/v0/index.json";\n'
                'pub const POINTER_FORMAT: &str = "teigdeig.site-pointer/1";\n'
                'fn key() -> String { format!("v1/hosts/{}.json", 1) }\n'
            ),
            "crates/api/src/route.rs": 'fn rest(path: &str) -> Option<&str> { path.strip_prefix("/v0/") }\n',
        }

    def setUp(self) -> None:
        super().setUp()
        self.released = {
            "migrations/registry/0001_registry.sql": ("0.1.0", hashlib.sha256(self.MIGRATION.encode()).hexdigest())
        }
        self.schemas = {"schemas/article-1.txt": ("0.1.0", hashlib.sha256(self.SCHEMA.encode()).hexdigest())}

    def reports(self, *expected: str) -> None:  # type: ignore[override]
        super().reports(release.problems(self.root, self.released, schemas=self.schemas), *expected)

    def on_the_way(self) -> None:
        """The trunk between two releases."""
        self.change("Cargo.toml", '"0.10.0"', '"0.11.0-dev"')

    def test_the_tree_as_it_is_holds(self) -> None:
        self.reports()

    # ------------------------------------------------------------ migrations

    def test_a_released_migration_that_was_edited_is_refused(self) -> None:
        self.change("migrations/registry/0001_registry.sql", "(id)", "(id, name)")
        self.reports("migrations/registry/0001_registry.sql: the migration was released with 0.1.0 and has changed")

    def test_a_released_migration_that_is_gone_is_refused(self) -> None:
        self.remove("migrations/registry/0001_registry.sql")
        self.reports("migrations/registry/0001_registry.sql: the migration was released with 0.1.0 and is gone")

    def test_between_releases_a_new_migration_may_come_and_change(self) -> None:
        self.on_the_way()
        self.write({"migrations/registry/0002_more.sql": "create table u (id);\n"})
        self.reports()

    def test_a_release_lists_every_migration_that_it_brings(self) -> None:
        self.write({"migrations/registry/0002_more.sql": "create table u (id);\n"})
        self.reports("migrations/registry/0002_more.sql: the version 0.10.0 has no suffix, so this is a release, and the migration is not in the list")

    def test_the_migrations_of_the_repository_are_the_released_ones(self) -> None:
        # The real list, on the real files: the list itself must be right.
        found = [line for line in release.problems(ROOT) if line.startswith("migrations/")]
        self.assertEqual(found, [])

    # --------------------------------------------------------------- schemas

    def test_a_released_schema_that_was_edited_is_refused(self) -> None:
        self.change("schemas/article-1.txt", "version: 1", "version: 1\nfield: more")
        self.reports("schemas/article-1.txt: the schema was released with 0.1.0 and has changed")

    def test_a_released_schema_whose_file_is_gone_is_refused(self) -> None:
        self.remove("schemas/article-1.txt")
        self.reports("schemas/article-1.txt: the schema was released with 0.1.0 and its file is gone")

    def test_a_released_version_that_is_not_in_the_code_is_refused(self) -> None:
        self.change("crates/core/src/content.rs", "version: 1,", "version: 2,")
        self.reports("schemas/article-1.txt: the schema was released with 0.1.0 and its version is not in the code")

    def test_a_released_schema_that_is_not_in_the_code_is_refused(self) -> None:
        self.change("crates/core/src/content.rs", 'id: "article",', 'id: "essay",')
        self.reports("schemas/article-1.txt: the schema was released with 0.1.0 and its version is not in the code")

    def test_the_schemas_of_the_repository_are_the_released_ones(self) -> None:
        # The real list, on the real files and the real code.
        found = [line for line in release.problems(ROOT) if line.startswith("schemas/")]
        self.assertEqual(found, [])

    # ----------------------------------------------------------- the version

    def test_the_trunk_on_its_way_to_the_next_version_holds(self) -> None:
        self.on_the_way()
        self.change("CHANGELOG.md", "Nothing yet.", "- Something new.")
        self.reports()

    def test_the_way_to_a_correction_holds(self) -> None:
        self.change("Cargo.toml", '"0.10.0"', '"0.10.1-dev"')
        self.reports()

    def test_a_major_version_that_the_owner_did_not_decide_is_refused(self) -> None:
        self.change("Cargo.toml", '"0.10.0"', '"1.0.0-dev"')
        self.reports("Cargo.toml: the version 1.0.0-dev is of series 1; a major version is the owner's explicit decision")

    def test_a_released_major_version_is_refused_too(self) -> None:
        self.change("Cargo.toml", '"0.10.0"', '"1.0.0"')
        self.change("CHANGELOG.md", "## 0.10.0 — 2027-05-01", "## 1.0.0 — 2027-06-01\n\nFirst major.\n\n## 0.10.0 — 2027-05-01")
        self.reports("Cargo.toml: the version 1.0.0 is of series 1")

    def test_a_version_of_two_numbers_is_refused(self) -> None:
        self.change("Cargo.toml", '"0.10.0"', '"0.10"')
        self.reports("Cargo.toml: the version of the workspace is '0.10'; a version is three numbers")

    def test_a_letter_in_front_is_refused(self) -> None:
        self.change("Cargo.toml", '"0.10.0"', '"v0.10.0"')
        self.reports("Cargo.toml: the version of the workspace is 'v0.10.0'")

    def test_another_suffix_is_refused(self) -> None:
        for suffix in ("-beta", "-dev.1", "+build", "-rc.1", "-DEV"):
            with self.subTest(suffix=suffix):
                self.write({"Cargo.toml": f'[workspace]\n\n[workspace.package]\nversion = "0.11.0{suffix}"\n'})
                self.reports(f"Cargo.toml: the version of the workspace is '0.11.0{suffix}'")

    def test_a_number_that_was_skipped_is_refused(self) -> None:
        for version in ("0.12.0-dev", "0.10.2-dev", "0.99.0-dev", "0.10.0-dev", "0.9.1-dev"):
            with self.subTest(version=version):
                self.write({"Cargo.toml": f'[workspace]\n\n[workspace.package]\nversion = "{version}"\n'})
                self.reports(f"Cargo.toml: the version {version} is not on its way to a release that follows the newest one, 0.10.0")

    def test_a_version_without_a_suffix_is_the_newest_release(self) -> None:
        self.change("Cargo.toml", '"0.10.0"', '"0.11.0"')
        self.reports("Cargo.toml: the version 0.11.0 has no suffix, so it is a release, and the newest release in the changelog is 0.10.0")

    def test_a_release_has_nothing_unreleased(self) -> None:
        self.change("CHANGELOG.md", "Nothing yet.", "- Something new.")
        self.reports("CHANGELOG.md: the version 0.10.0 has no suffix, so this is a release, and something stands under “Unreleased”")

    def test_a_crate_with_a_version_of_its_own_is_refused(self) -> None:
        self.change("workers/studio/Cargo.toml", "version.workspace = true", 'version = "0.10.0"')
        self.reports("workers/studio/Cargo.toml: a crate takes its version from the workspace")

    def test_a_crate_anywhere_in_the_tree_is_held_to_it(self) -> None:
        self.write({"apps/deep/er/Cargo.toml": '[package]\nname = "er"\nversion = "1.0.0"\n'})
        self.reports("apps/deep/er/Cargo.toml: a crate takes its version from the workspace")

    def test_the_root_is_no_package(self) -> None:
        self.change("Cargo.toml", "[workspace.package]", '[package]\nname = "root"\nversion = "1.0.0"\n\n[workspace.package]')
        self.reports("Cargo.toml: the root is a workspace and no package")

    # --------------------------------------------------------- the changelog

    def test_the_changelog_begins_with_what_is_unreleased(self) -> None:
        self.change("CHANGELOG.md", "## Unreleased\n\nNothing yet.\n\n", "")
        self.reports("CHANGELOG.md: the first section is “Unreleased”")

    def test_a_release_without_its_day_is_refused(self) -> None:
        self.change("CHANGELOG.md", "## 0.9.0 — 2027-04-01", "## 0.9.0 — not yet released")
        self.reports("CHANGELOG.md: the section “0.9.0 — not yet released” is not a release")

    def test_a_day_that_does_not_exist_is_refused(self) -> None:
        self.change("CHANGELOG.md", "## 0.9.0 — 2027-04-01", "## 0.9.0 — 2027-99-99")
        self.reports("CHANGELOG.md: the section “0.9.0 — 2027-99-99” is not a release")

    def test_a_release_cannot_be_earlier_than_the_one_before_it(self) -> None:
        self.change("CHANGELOG.md", "## 0.10.0 — 2027-05-01", "## 0.10.0 — 2027-03-01")
        self.reports("CHANGELOG.md: a release has an earlier day than the release before it")

    def test_a_release_with_a_letter_in_front_is_refused(self) -> None:
        self.change("CHANGELOG.md", "## 0.9.0 — 2027-04-01", "## v0.9.0 — 2027-04-01")
        self.reports("CHANGELOG.md: the section “v0.9.0 — 2027-04-01” is not a release")

    def test_a_mark_in_the_heading_of_a_release_is_refused(self) -> None:
        self.change("CHANGELOG.md", "## 0.9.0 — 2027-04-01", "## 0.9.0 — 2027-04-01 (withdrawn)")
        self.reports("CHANGELOG.md: the section “0.9.0 — 2027-04-01 (withdrawn)” is not a release")

    def test_a_version_headed_at_another_level_is_refused(self) -> None:
        for heading in ("# 1.0.0 — 2027-06-01", "### 1.0.0 — 2027-06-01", "1.0.0 — 2027-06-01\n------"):
            with self.subTest(heading=heading):
                self.write({"CHANGELOG.md": f"# Changelog\n\n## Unreleased\n\nNothing yet.\n\n{heading}\n\nFirst major.\n\n## 0.10.0 — 2027-05-01\n\nTenth.\n"})
                self.reports("is headed like a version; a release is a section “## MAJOR.MINOR.PATCH — YYYY-MM-DD”")

    def test_versions_are_ordered_as_numbers_not_as_text(self) -> None:
        # As text, "0.9.0" sorts after "0.10.0". As numbers it comes before.
        self.change("CHANGELOG.md", "## 0.10.0 — 2027-05-01\n\nTenth.\n\n## 0.9.0 — 2027-04-01\n\nNinth.",
                    "## 0.9.0 — 2027-04-01\n\nNinth.\n\n## 0.10.0 — 2027-05-01\n\nTenth.")
        self.reports("CHANGELOG.md: the releases stand newest first")

    def test_a_release_that_stands_twice_is_refused(self) -> None:
        self.change("CHANGELOG.md", "## 0.1.0 — 2026-12-31", "## 0.9.0 — 2026-12-31")
        self.reports("CHANGELOG.md: the releases stand newest first, each once")

    # ------------------------------------------------------- the interfaces

    def test_the_public_contract_in_another_version_is_refused(self) -> None:
        self.change("crates/core/src/render.rs", "/content/v0/index.json", "/content/v1/index.json")
        self.reports("crates/core/src/render.rs:2: the public contract is named in version 1, and the promised one is 0")

    def test_a_public_format_in_another_version_is_refused(self) -> None:
        self.change("crates/core/src/render.rs", "content-index/0", "content-index/1")
        self.reports("crates/core/src/render.rs:1: a format of the public contract is named in version 1")

    def test_the_studios_interface_in_another_version_is_refused(self) -> None:
        self.write({"workers/studio/src/extra.rs": 'const NEXT: &str = "/v1/tenants";\n'})
        self.reports("workers/studio/src/extra.rs:1: the studio's interface for programs is named in version 1")

    def test_a_number_that_only_counts_is_left_alone(self) -> None:
        # The layout of the bucket and the formats of its objects count from 1.
        self.write({"crates/core/src/more.rs": 'const A: &str = "teigdeig.release-manifest/2";\nconst B: &str = "v2/tenants";\n'})
        self.reports()

    def test_a_test_may_ask_for_a_version_that_does_not_exist(self) -> None:
        self.write({"crates/api/src/route/tests.rs": 'const ALMOST: &str = "/v1/tenants";\n'})
        self.reports()

    def test_an_interface_that_no_code_names_is_reported(self) -> None:
        self.remove("crates/api/src/route.rs")
        self.reports("no code names the studio's interface for programs; this check would prove nothing")

    def test_the_interfaces_of_the_repository_are_named_as_promised(self) -> None:
        found = [line for line in release.problems(ROOT) if "interface" in line or "contract" in line]
        self.assertEqual(found, [])


class Workflows(Planted):
    def tree(self) -> dict[str, str]:
        return {
            ".github/workflows/ci.yml": (
                "name: CI\n\non:\n  push:\n    branches: [main]\n  pull_request:\n\n"
                "permissions:\n  contents: read\n\n"
                "jobs:\n  gates:\n    runs-on: ubuntu-24.04\n    steps:\n"
                f"      - uses: actions/checkout@{COMMIT} # v7\n"
                "      - name: The gates\n        run: python3 tools/gate.py\n"
            )
        }

    def reports(self, *expected: str) -> None:  # type: ignore[override]
        super().reports(workflows.problems(self.root), *expected)

    def test_the_tree_as_it_is_holds(self) -> None:
        self.reports()

    def test_a_tree_without_workflows_holds(self) -> None:
        self.remove(".github/workflows/ci.yml")
        self.reports()

    def test_an_action_named_by_a_tag_is_refused(self) -> None:
        self.change(".github/workflows/ci.yml", f"actions/checkout@{COMMIT}", "actions/checkout@v7")
        self.reports("the action actions/checkout@v7 is not named by its commit")

    def test_an_action_named_by_a_short_commit_is_refused(self) -> None:
        self.change(".github/workflows/ci.yml", f"actions/checkout@{COMMIT}", "actions/checkout@0123456")
        self.reports("the action actions/checkout@0123456 is not named by its commit")

    def test_a_quoted_action_is_read_as_what_it_names(self) -> None:
        self.change(".github/workflows/ci.yml", f"actions/checkout@{COMMIT}", f'"actions/checkout@{COMMIT}"')
        self.reports()

    def test_an_action_of_the_repository_itself_is_allowed(self) -> None:
        self.change(".github/workflows/ci.yml", f"actions/checkout@{COMMIT}", "./.github/actions/setup")
        self.reports()

    def test_a_workflow_must_say_what_its_token_may_do(self) -> None:
        self.change(".github/workflows/ci.yml", "permissions:\n  contents: read\n\n", "")
        self.reports("the workflow does not say what its token may do")

    def test_a_token_that_may_write_is_refused(self) -> None:
        self.change(".github/workflows/ci.yml", "contents: read", "contents: read\n  packages: write")
        self.reports("the token may write packages; a workflow may only read")

    def test_permissions_in_one_word_are_refused(self) -> None:
        self.change(".github/workflows/ci.yml", "permissions:\n  contents: read\n", "permissions: write-all\n")
        self.reports("the permissions are a list of what the token may read")

    def test_a_job_does_not_widen_what_the_workflow_allows(self) -> None:
        self.change(
            ".github/workflows/ci.yml",
            "    runs-on: ubuntu-24.04\n",
            "    runs-on: ubuntu-24.04\n    permissions:\n      contents: write\n",
        )
        self.reports("a job sets permissions of its own")

    def test_running_with_the_rights_of_the_trunk_on_foreign_code_is_refused(self) -> None:
        self.change(".github/workflows/ci.yml", "  pull_request:\n", "  pull_request_target:\n")
        self.reports("pull_request_target runs with the rights of the trunk")


class Book(Planted):
    def tree(self) -> dict[str, str]:
        files = {name: f"{name}\n" for name in book.TOP_LEVEL}
        files.update(
            {
                "docs/src/SUMMARY.md": (
                    "# Summary\n\n[Introduction](introduction.md)\n\n"
                    "- [Decision records](adr/index.md)\n  - [0001](adr/0001-records.md)\n  - [0002](adr/0002-language.md)\n"
                ),
                "docs/src/introduction.md": "# Introduction\n",
                "docs/src/adr/index.md": "# Decision records\n\n- [0001](0001-records.md)\n- [0002](0002-language.md)\n",
                "docs/src/adr/0001-records.md": "# 0001 — Decisions are recorded\n\n**Status.** Accepted\n",
                "docs/src/adr/0002-language.md": "# 0002 — The language\n\n**Status.** Proposed\n",
            }
        )
        return files

    def reports(self, *expected: str) -> None:  # type: ignore[override]
        super().reports(book.problems(self.root), *expected)

    def test_the_tree_as_it_is_holds(self) -> None:
        self.reports()

    def test_a_missing_file_at_the_top_is_reported(self) -> None:
        self.remove("SECURITY.md")
        self.reports("SECURITY.md: is missing")

    def test_a_page_that_nobody_can_find_is_reported(self) -> None:
        self.write({"docs/src/design/lost.md": "# Lost\n"})
        self.reports("docs/src/design/lost.md: the page is not in docs/src/SUMMARY.md")

    def test_a_table_of_contents_that_names_no_page_is_reported(self) -> None:
        self.remove("docs/src/introduction.md")
        self.reports("docs/src/SUMMARY.md: names a page that does not exist: introduction.md")

    def test_a_book_without_a_table_of_contents_is_reported(self) -> None:
        self.remove("docs/src/SUMMARY.md")
        self.reports("docs/src/SUMMARY.md: is missing")

    def test_a_record_that_the_index_does_not_name_is_reported(self) -> None:
        self.change("docs/src/adr/index.md", "- [0002](0002-language.md)\n", "")
        self.reports("docs/src/adr/0002-language.md: the record is not in docs/src/adr/index.md")

    def test_a_record_without_a_known_state_is_reported(self) -> None:
        self.change("docs/src/adr/0002-language.md", "**Status.** Proposed", "**Status.** Perhaps")
        self.reports("docs/src/adr/0002-language.md: needs a line `**Status.**`")

    def test_a_record_whose_title_lacks_its_number_is_reported(self) -> None:
        self.change("docs/src/adr/0002-language.md", "# 0002 — The language", "# The language")
        self.reports("docs/src/adr/0002-language.md: the title starts with its number")

    def test_a_gap_in_the_numbers_is_reported(self) -> None:
        self.remove("docs/src/adr/0002-language.md")
        self.write({"docs/src/adr/0003-language.md": "# 0003 — The language\n\n**Status.** Proposed\n"})
        self.change("docs/src/SUMMARY.md", "0002-language.md", "0003-language.md")
        self.change("docs/src/adr/index.md", "0002-language.md", "0003-language.md")
        self.reports("docs/src/adr: the decision records are numbered from 0001 without gaps")

    def test_a_record_with_another_kind_of_name_is_reported(self) -> None:
        self.write({"docs/src/adr/notes.md": "# Notes\n"})
        self.change("docs/src/SUMMARY.md", "  - [0002]", "  - [Notes](adr/notes.md)\n  - [0002]")
        self.reports("docs/src/adr/notes.md: a decision record is named NNNN-words.md")


class Rfcs(Planted):
    def tree(self) -> dict[str, str]:
        return {
            "rfcs/README.md": (
                "# RFCs\n\n- [RFC 000](./done/000-policy.md)\n- [RFC 001](./accepted/001-foundation.md),\n"
                "  [its handoff](./handoffs/001-foundation/README.md)\n- [RFC 002](./proposed/002-pages.md)\n"
                "- [RFC 003](./archive/003-other-pages.md)\n- [RFC 004](./archive/004-gone.md)\n"
            ),
            "rfcs/done/000-policy.md": (
                "# RFC 000 — The policy\n\n**Status.** Implemented\n\nAn index looks like this:\n\n"
                "```md\n- [RFC 010](./done/010-an-example.md)\n```\n\nand a link like `[this](./nowhere.md)`.\n"
            ),
            "rfcs/accepted/001-foundation.md": "# RFC 001 — The foundation\n\n**Status.** Accepted\n",
            "rfcs/proposed/002-pages.md": "# RFC 002 — Pages\n\n**Status.** Proposed\n",
            "rfcs/archive/003-other-pages.md": "# RFC 003 — Other pages\n\n**Status.** Superseded by RFC 002\n",
            "rfcs/archive/004-gone.md": "# RFC 004 — Gone\n\n**Status.** Withdrawn\n",
            "rfcs/handoffs/001-foundation/README.md": "# Handoff\n\n[The RFC](../../accepted/001-foundation.md), [unit 1](./01-reading.md)\n",
            "rfcs/handoffs/001-foundation/01-reading.md": "# Unit 1\n",
            "rfcs/templates/rfc.md": "# RFC NNN — Title\n\n**Status.** Draft\n",
        }

    def reports(self, *expected: str) -> None:  # type: ignore[override]
        super().reports(rfcs.problems(self.root), *expected)

    def test_the_tree_as_it_is_holds(self) -> None:
        self.reports()

    def test_a_status_that_contradicts_its_folder_is_reported(self) -> None:
        self.change("rfcs/accepted/001-foundation.md", "**Status.** Accepted", "**Status.** Implemented")
        self.reports("rfcs/accepted/001-foundation.md: the status is “Implemented”, and the folder accepted/ means Accepted")

    def test_an_rfc_without_a_status_is_reported(self) -> None:
        self.change("rfcs/proposed/002-pages.md", "**Status.** Proposed\n", "")
        self.reports("rfcs/proposed/002-pages.md: needs a line `**Status.**`")

    def test_an_rfc_whose_title_lacks_its_number_is_reported(self) -> None:
        self.change("rfcs/proposed/002-pages.md", "# RFC 002 — Pages", "# Pages")
        self.reports("rfcs/proposed/002-pages.md: the title is `# RFC 002 — …`")

    def test_a_number_that_is_used_twice_is_reported(self) -> None:
        self.write({"rfcs/draft/002-again.md": "# RFC 002 — Again\n\n**Status.** Draft\n"})
        self.change("rfcs/README.md", "# RFCs\n", "# RFCs\n\n- [RFC 002 again](./draft/002-again.md)\n")
        self.reports("the number 002 is also the one of rfcs/")

    def test_an_rfc_that_the_index_does_not_name_is_reported(self) -> None:
        self.write({"rfcs/draft/005-idea.md": "# RFC 005 — An idea\n\n**Status.** Draft\n"})
        self.reports("rfcs/draft/005-idea.md: the RFC is not in rfcs/README.md")

    def test_an_rfc_that_moved_without_its_index_is_reported(self) -> None:
        (self.root / "rfcs/done").mkdir(exist_ok=True)
        (self.root / "rfcs/accepted/001-foundation.md").rename(self.root / "rfcs/done/001-foundation.md")
        self.change("rfcs/done/001-foundation.md", "**Status.** Accepted", "**Status.** Implemented")
        self.reports(
            "rfcs/done/001-foundation.md: the RFC is not in rfcs/README.md",
            "rfcs/README.md: the link to ./accepted/001-foundation.md leads nowhere",
            "rfcs/handoffs/001-foundation/README.md: the link to ../../accepted/001-foundation.md leads nowhere",
        )

    def test_an_rfc_outside_the_folder_of_a_state_is_reported(self) -> None:
        self.write({"rfcs/006-loose.md": "# RFC 006 — Loose\n\n**Status.** Draft\n"})
        self.reports("rfcs/006-loose.md: an RFC lives in the folder of its state")

    def test_a_folder_that_is_no_state_is_reported(self) -> None:
        self.write({"rfcs/pending/007-waiting.md": "# RFC 007 — Waiting\n\n**Status.** Draft\n"})
        self.reports("rfcs/pending: not a folder of the lifecycle")

    def test_a_file_that_is_named_like_no_rfc_is_reported(self) -> None:
        self.write({"rfcs/draft/notes.md": "# Notes\n"})
        self.reports("rfcs/draft/notes.md: an RFC is a file named NNN-words.md")

    def test_a_handoff_of_no_rfc_is_reported(self) -> None:
        self.write({"rfcs/handoffs/009-nothing/README.md": "# Handoff\n"})
        self.reports("rfcs/handoffs/009-nothing: there is no RFC of this name")

    def test_a_handoff_with_a_state_of_its_own_is_reported(self) -> None:
        self.write({"rfcs/handoffs/001-foundation/done/01-reading.md": "# Unit 1\n"})
        self.reports("rfcs/handoffs/001-foundation/done: a handoff has no state of its own")

    def test_a_link_that_leads_nowhere_is_reported(self) -> None:
        self.change("rfcs/handoffs/001-foundation/README.md", "./01-reading.md", "./02-missing.md")
        self.reports("rfcs/handoffs/001-foundation/README.md: the link to ./02-missing.md leads nowhere")

    def test_a_tree_without_an_index_is_reported(self) -> None:
        self.remove("rfcs/README.md")
        self.reports("rfcs/README.md: the index of the RFCs is missing")


class Content(Planted):
    def tree(self) -> dict[str, str]:
        return {
            "README.md": "Write to someone@example.com, or to 192.0.2.7, or run it on 127.0.0.1:8787.\n",
            "docs/notes.md": "The digest 0f:1e is short, and version 1.101.0 is no address.\n",
            # A version in a file that a tool writes may look like an address.
            "Cargo.lock": 'name = "windows-sys"\nversion = "' + ".".join(["10", "52", "0", "6"]) + '"\n',
        }

    def reports(self, *expected: str) -> None:  # type: ignore[override]
        paths = sorted(path for path in self.root.rglob("*") if path.is_file())
        super().reports(content.scan(paths, self.root), *expected)

    def test_the_tree_as_it_is_holds(self) -> None:
        self.reports()

    def test_a_home_directory_is_reported(self) -> None:
        self.write({"docs/notes.md": "first line\nIt is in /ho" + "me/somebody/work.\n"})
        self.reports("docs/notes.md:2: a home directory")

    def test_a_home_directory_of_another_system_is_reported(self) -> None:
        self.write({"docs/notes.md": "It is in /Us" + "ers/Somebody/work and in C:\\Us" + "ers\\somebody.\n"})
        self.reports("docs/notes.md:1: a home directory")

    def test_the_private_working_folder_is_reported(self) -> None:
        self.write({"docs/notes.md": "See " + content.PRIVATE_FOLDER + "/tasks.\n"})
        self.reports("docs/notes.md:1: the private working folder")

    def test_a_hardware_address_is_reported(self) -> None:
        self.write({"docs/notes.md": "The card is " + ":".join(["00", "1b", "44", "11", "3a", "b7"]) + ".\n"})
        self.reports("docs/notes.md:1: a hardware address")

    def test_a_private_key_is_reported(self) -> None:
        self.write({"docs/notes.md": "-----BEGIN OPENSSH " + "PRIVATE KEY-----\n"})
        self.reports("docs/notes.md:1: a private key")

    def test_a_token_is_reported(self) -> None:
        self.write({"docs/notes.md": "token: gh" + "p_" + "a1B2" * 9 + "\n"})
        self.reports("docs/notes.md:1: something shaped like a token")

    def test_an_address_of_a_person_is_reported(self) -> None:
        self.write({"docs/notes.md": "Write to somebody" + "@" + "mail.somewhere.org.\n"})
        self.reports("docs/notes.md:1: an address of a person or a service")

    def test_a_network_address_is_reported(self) -> None:
        address = ".".join(["10", "20", "30", "40"])
        self.write({"docs/notes.md": f"It listens on {address}:8787\nand ({address})\n"})
        self.reports("docs/notes.md:1: a network address", "docs/notes.md:2: a network address")

    def test_a_network_address_at_the_end_of_a_sentence_is_reported(self) -> None:
        self.write({"docs/notes.md": "The server is " + ".".join(["10", "20", "30", "40"]) + ".\n"})
        self.reports("docs/notes.md:1: a network address")

    def test_what_looks_like_an_address_is_reported_outside_the_files_that_tools_write(self) -> None:
        self.write({"docs/notes.md": (self.root / "Cargo.lock").read_text(encoding="utf-8")})
        self.reports("docs/notes.md:2: a network address")

    def test_a_longer_run_of_numbers_is_no_address(self) -> None:
        self.write({"docs/notes.md": "Build " + ".".join(["10", "20", "30", "40", "50"]) + " and 300.1.1.1 are none.\n"})
        self.reports()

    def test_a_file_that_usually_holds_a_secret_is_reported(self) -> None:
        self.write({".env": "A=1\n", "workers/studio/.dev.vars": "B=2\n", "keys/site.pem": "x\n"})
        self.reports(
            ".env: a file of this name usually holds a secret",
            "workers/studio/.dev.vars: a file of this name usually holds a secret",
            "keys/site.pem: a file of this name usually holds a secret",
        )

    def test_a_file_that_is_not_text_is_reported(self) -> None:
        self.write({"docs/picture.png": b"\x89PNG\r\n\x1a\n\x00\xff\xfe"})
        self.reports("docs/picture.png: not a text file in UTF-8")


class Anchors(Planted):
    def tree(self) -> dict[str, str]:
        return {
            "README.md": "# The project\n",
            "docs/src/design/delivery.md": (
                "# Delivery\n\n[its cost](#what-a-request-costs), [tenancy](tenancy.md#suspension),\n"
                "[the project](../../../README.md#the-project), [elsewhere](https://example.com/page#part)\n\n"
                "An example: `[x](tenancy.md#no-such-heading)`\n\n## What a request costs\n"
            ),
            "docs/src/design/tenancy.md": "# Tenancy\n\n## Suspension\n",
            "docs/book/html/design/delivery.html": '<h1 id="delivery">D</h1><h2 id="what-a-request-costs">W</h2>',
            "docs/book/html/design/tenancy.html": '<h1 id="tenancy">T</h1><h2 id="suspension">S</h2>',
        }

    def reports(self, *expected: str) -> None:  # type: ignore[override]
        super().reports(anchors.problems(self.root), *expected)

    def test_the_tree_as_it_is_holds(self) -> None:
        self.reports()

    def test_a_heading_that_another_page_lacks_is_reported(self) -> None:
        self.change("docs/src/design/delivery.md", "tenancy.md#suspension", "tenancy.md#suspended")
        self.reports("docs/src/design/delivery.md: the page tenancy.md has no heading #suspended")

    def test_a_heading_that_the_page_itself_lacks_is_reported(self) -> None:
        self.change("docs/src/design/delivery.md", "(#what-a-request-costs)", "(#what-it-costs)")
        self.reports("docs/src/design/delivery.md: the page delivery.md has no heading #what-it-costs")

    def test_a_page_that_was_not_built_is_reported(self) -> None:
        self.remove("docs/book/html/design/tenancy.html")
        self.reports("docs/src/design/delivery.md: the link to tenancy.md#suspension names a page that was not built")


if __name__ == "__main__":
    unittest.main()
