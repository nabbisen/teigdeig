"""The checks, checked.

A check that cannot fail proves nothing. For every check there is a small
tree here that keeps its rule, and for every part of the rule a defect that
is planted into that tree. The tree as it is must be reported clean; each
defect must be reported, and nothing else with it.

Two things hold the self-test itself. Each alternative of a pattern that
forbids is written in its check with a sample: the case plants it, sees it
reported, leaves the alternative out and sees it pass (`Alternatives`). And
the self-test follows its own run: a line of a check that reports a problem,
and that no case reached, fails it (`reporting_lines` says what counts).

The `policy` gate runs these before it runs the checks on the working
copy. To run them alone, from the root of the repository (the whole module:
a part of it does not reach every line):

    python3 -B -m unittest tools/checks/selftest.py

What is planted here is spelled in parts where it would otherwise be found
by the check `content` in this very file.
"""

from __future__ import annotations

import ast
import copy
import hashlib
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from . import anchors, bindings, book, content, layers, placement, proofs, release, rfcs, versions, workflows
from .common import ROOT, Alternative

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

    def test_the_lists_are_those_of_the_crates_of_the_repository(self) -> None:
        # The manifests themselves, so that no list loses or gains a name
        # unnoticed.
        self.assertEqual(layers.problems(ROOT), [])

    def test_a_workspace_that_cargo_cannot_read_is_refused(self) -> None:
        scratch = ROOT / "target" / "tmp"
        scratch.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=scratch, prefix="selftest-") as directory:
            root = Path(directory)
            (root / "Cargo.toml").write_text("not a manifest\n", encoding="utf-8")
            Planted.reports(self, layers.problems(root), "cargo metadata failed:")  # type: ignore[arg-type]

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

    def test_the_public_worker_must_not_reach_the_interface_of_the_studio(self) -> None:
        self.depend("teigdeig-delivery", "teigdeig-api")
        self.reports(
            "teigdeig-delivery: depends on teigdeig-api (normal), which its list does not allow",
            "teigdeig-worker-delivery: the public Worker reaches teigdeig-api",
            "teigdeig-worker-delivery: the public Worker reaches teigdeig-app",
        )

    def test_the_public_worker_must_not_reach_the_test_kit(self) -> None:
        self.depend("teigdeig-worker-delivery", "teigdeig-testkit")
        self.reports(
            "teigdeig-worker-delivery: depends on teigdeig-testkit (normal), which its list does not allow",
            "teigdeig-worker-delivery: the public Worker reaches teigdeig-testkit",
            "teigdeig-worker-delivery: the public Worker reaches teigdeig-app",
            "teigdeig-worker-delivery: the public Worker reaches rusqlite",
            "teigdeig-worker-delivery: depends on teigdeig-testkit, which exists for tests",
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
            "Cargo.toml": '[workspace]\n\n[workspace.lints.rust]\nunsafe_code = "forbid"\n',
            "crates/core/Cargo.toml": '[package]\nname = "core"\n\n[lints]\nworkspace = true\n',
            "crates/core/src/authz.rs": "pub fn authorize() {}\npub fn authorize_operator() {}\n\n#[cfg(test)]\nmod tests;\n",
            "crates/core/src/authz/tests.rs": "fn proves() {\n    authorize();\n    authorize_operator();\n}\n",
            "crates/app/src/lib.rs": "pub mod access;\npub mod control;\n",
            "crates/app/src/access.rs": self.MODULE,
            "crates/app/src/control.rs": "pub fn find_principal() {}\npub fn tenants_of() {}\n",
            "crates/app/src/authoring.rs": (
                "/// Takes what [`authorize`] made.\n// authorize_operator, execute_text\nfn save() {}\n"
                "#[cfg(test)]\nmod tests;\n"
            ),
            "crates/app/src/authoring/tests.rs": "fn saves() {\n    authorize();\n}\n",
            "crates/api/src/sign_in.rs": "fn sign_in() {\n    open_operator();\n    find_principal();\n}\n",
            "crates/api/src/handlers.rs": (
                "fn dispatch() {\n    let authorized = reauthorize();\n    open_session();\n    tenants_of();\n}\n"
            ),
            "crates/testkit/src/fixture.rs": "fn stage() {\n    authorize_operator();\n    authorize();\n}\n",
            "workers/adapters/src/database.rs": (
                "impl Database {\n    pub async fn execute_text(&self) {}\n}\nimpl SqlExecutor for Database {}\n"
            ),
            "workers/probe/src/stores.rs": "fn ask(database: &Database) {\n    database.execute_text();\n}\n",
            "workers/studio/src/platform.rs": "fn registry() {}\nimpl Ports for Platform {}\n",
            # Every other place where a port is implemented.
            "workers/adapters/src/bucket.rs": "impl Bucket for Published {}\n",
            "crates/testkit/src/world.rs": "impl Ports for World {}\n",
            "crates/testkit/src/borrowed_ports/tests.rs": (
                "impl Ports for Borrowing<'_> {}\nimpl SqlExecutor for SaysOwner<'_> {}\n"
            ),
            "crates/testkit/examples/registry_seal_handed_out.rs": "impl Ports for Borrowed<'_> {}\n",
            "crates/testkit/examples/tenant_data_seal_handed_out.rs": "impl Ports for Borrowed<'_> {}\n",
            "crates/testkit/examples/bucket_seal_handed_out.rs": "impl Ports for Borrowed<'_> {}\n",
            "crates/testkit/examples/operator_seal_handed_out.rs": "impl Ports for Borrowed<'_> {}\n",
            "crates/testkit/src/sqlite.rs": "impl SqlExecutor for SqliteDatabase {}\n",
            "crates/testkit/src/bucket.rs": "impl teigdeig_app::ports::Bucket for MemoryBucket {}\n",
            "crates/testkit/src/contracts/tests.rs": "impl Bucket for BrokenBucket<'_> {}\n",
        }

    MODULE = (
        "use teigdeig_core::authz::authorize;\npub fn open_session() {\n    authorize();\n}\n"
        "pub fn open_operator() {\n    authorize_operator();\n}\n"
    )

    def pinned(self) -> proofs.Pinned:
        return proofs.Pinned(proofs.MODULE.file, hashlib.sha256(self.MODULE.encode()).hexdigest())

    def problems(self, places: tuple[proofs.Place, ...] = proofs.PORT_PLACES) -> list[str]:
        return proofs.problems(self.root, places, self.pinned())

    def reports(self, *expected: str) -> None:  # type: ignore[override]
        super().reports(self.problems(), *expected)

    def test_the_tree_as_it_is_holds(self) -> None:
        self.reports()

    def test_access_to_a_tenant_is_proved_in_one_place(self) -> None:
        self.change("crates/api/src/handlers.rs", "reauthorize()", "authorize()")
        self.reports("crates/api/src/handlers.rs:2: `authorize` is named here; the proof of access to a tenant")

    def test_a_use_case_does_not_prove_access_for_itself(self) -> None:
        self.change("crates/app/src/authoring.rs", "fn save() {}", "fn save() {\n    teigdeig_core::authz::authorize();\n}")
        self.reports("crates/app/src/authoring.rs:4: `authorize` is named here")

    def test_a_name_that_comes_in_under_another_is_found(self) -> None:
        handlers = "use teigdeig_core::authz::authorize as open;\n" + self.tree()["crates/api/src/handlers.rs"]
        self.write({"crates/api/src/handlers.rs": handlers})
        self.reports("crates/api/src/handlers.rs:1: `authorize` is named here")

    def test_the_sign_in_does_not_prove_the_operator_for_itself(self) -> None:
        self.change("crates/api/src/sign_in.rs", "open_operator();", "open_operator();\n    authorize_operator();")
        self.reports("crates/api/src/sign_in.rs:3: `authorize_operator` is named here; the proof of the operator")

    def test_the_operator_is_proved_in_one_place(self) -> None:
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


    # ------------------------------------------- the module that makes sessions

    # The first patch of the third finding of the reading of the foundation: a
    # second place in the file that `authorize` was allowed in.
    SECOND_PLACE = (
        "\npub fn access_without_asking(tenant: TenantId, principal: PrincipalId) -> TenantAccess {\n"
        "    let membership = Membership { tenant, principal, role: Role::Owner };\n"
        "    authorize(tenant, TenantState::Active, principal, Some(membership))\n"
        "}\n"
    )

    def test_patch_a_a_second_place_in_the_file_that_was_allowed(self) -> None:
        self.change("crates/app/src/control.rs", "tenants_of() {}\n", "tenants_of() {}\n" + self.SECOND_PLACE)
        self.reports("crates/app/src/control.rs:6: `authorize` is named here")

    def test_patch_a_a_second_place_in_the_module_changes_the_module(self) -> None:
        self.write({"crates/app/src/access.rs": self.MODULE + self.SECOND_PLACE})
        self.reports("crates/app/src/access.rs: the module that makes sessions has changed")

    def test_any_change_of_the_module_is_reported_with_its_new_digest(self) -> None:
        changed = self.MODULE + "// A comment more.\n"
        self.write({"crates/app/src/access.rs": changed})
        self.reports("crates/app/src/access.rs: the module that makes sessions has changed")
        self.assertIn(hashlib.sha256(changed.encode()).hexdigest(), self.problems()[0])

    def test_the_digest_that_is_held_is_of_the_module_of_the_repository(self) -> None:
        self.assertEqual(
            hashlib.sha256((ROOT / proofs.MODULE.file).read_bytes()).hexdigest(), proofs.MODULE.digest
        )

    def test_a_module_that_is_gone_is_reported(self) -> None:
        (self.root / "crates/app/src/access.rs").unlink()
        self.reports("crates/app/src/access.rs: there is no such file")

    def test_the_module_that_is_held_is_the_one_that_is_declared(self) -> None:
        self.change("crates/app/src/lib.rs", "pub mod access;", "pub mod access {}")
        self.reports("crates/app/src/lib.rs: the module of crates/app/src/access.rs is declared here")
        (self.root / "crates/app/src/lib.rs").unlink()
        self.reports("crates/app/src/lib.rs: the module of crates/app/src/access.rs is declared here")

    # ----------------------------------------------- who a request acts for

    def test_the_operator_is_opened_and_a_principal_found_in_the_sign_in_only(self) -> None:
        for name in ("open_operator", "find_principal"):
            for file in ("crates/api/src/handlers.rs", "workers/studio/src/platform.rs"):
                with self.subTest(name=name, file=file):
                    self.write({file: self.tree()[file] + f"fn more() {{\n    {name}();\n}}\n"})
                    line = self.tree()[file].count("\n") + 2
                    self.reports(f"{file}:{line}: `{name}` is named here")
                    self.write({file: self.tree()[file]})

    def test_a_session_and_the_tenants_are_asked_for_once_in_the_handlers(self) -> None:
        for name in ("open_session", "tenants_of"):
            with self.subTest(name=name):
                self.write({"crates/api/src/handlers.rs": self.tree()["crates/api/src/handlers.rs"] + f"fn more() {{\n    {name}();\n}}\n"})
                self.reports(f"crates/api/src/handlers.rs: `{name}` stands 2 times here and the check allows 1")
                self.write({"crates/api/src/handlers.rs": self.tree()["crates/api/src/handlers.rs"].replace(f"    {name}();\n", "")})
                self.reports(f"crates/api/src/handlers.rs: `{name}` stands 0 times here and the check allows 1")

    def test_the_sign_in_opens_no_session_of_a_tenant(self) -> None:
        for name in ("open_session", "tenants_of"):
            with self.subTest(name=name):
                self.write({"crates/api/src/sign_in.rs": self.tree()["crates/api/src/sign_in.rs"] + f"fn more() {{\n    {name}();\n}}\n"})
                self.reports(f"crates/api/src/sign_in.rs:6: `{name}` is named here")

    def test_the_file_that_makes_a_lookup_does_not_hand_it_on(self) -> None:
        for name in ("find_principal", "tenants_of"):
            with self.subTest(name=name):
                self.write({"crates/app/src/control.rs": self.tree()["crates/app/src/control.rs"] + f"pub fn again() {{\n    {name}();\n}}\n"})
                self.reports(f"crates/app/src/control.rs: `{name}` stands 2 times here and the check allows 1")

    def test_none_of_the_four_comes_in_under_another_name_where_it_is_allowed(self) -> None:
        for name, file in (
            ("open_operator", "crates/api/src/sign_in.rs"),
            ("find_principal", "crates/api/src/sign_in.rs"),
            ("open_session", "crates/api/src/handlers.rs"),
            ("tenants_of", "crates/api/src/handlers.rs"),
        ):
            with self.subTest(name=name):
                self.write({file: self.tree()[file].replace(f"    {name}();\n", "    other();\n") + f"pub use a::{name} as other;\n"})
                line = self.tree()[file].count("\n") + 1
                self.reports(f"{file}:{line}: `{name}` comes in under another name here")
                self.write({file: self.tree()[file]})

    # ----------------------------------------------- what implements the ports

    def implemented(self, text: str) -> None:
        self.write({"crates/app/src/planted.rs": text})

    def test_a_name_in_code_that_begins_like_a_comment_is_found(self) -> None:
        # The line begins with `//` and is code: it ends the comment that the
        # line before it opened. rustc 1.101.0 compiles the form.
        for name, why in (
            ("authorize", "the proof of access to a tenant"),
            ("authorize_operator", "the proof of the operator"),
            ("execute_text", "statements of the catalogue"),
        ):
            with self.subTest(name=name):
                self.write(
                    {"crates/app/src/planted.rs": f"fn f() {{ let a = 1; /*\n// */ let b = {name}(a);\n}}\n"}
                )
                found = self.problems()
                self.reports(f"crates/app/src/planted.rs:2: `{name}` is named here")
                self.assertIn(why, found[0])

    def test_a_name_in_a_comment_or_in_a_string_calls_nothing(self) -> None:
        self.write(
            {
                "crates/app/src/planted.rs": (
                    "/* authorize, /* execute_text */ authorize_operator */\n"
                    'const A: &str = "authorize";\nconst B: &str = r#"execute_text authorize_operator"#;\n'
                    "fn reauthorize(authorize_more: u8) {}\n"
                )
            }
        )
        self.reports()

    def test_a_port_is_implemented_only_where_it_is_listed(self) -> None:
        for port in ("Ports", "SqlExecutor", "Bucket"):
            with self.subTest(port=port):
                self.implemented(f"struct Other;\nimpl teigdeig_app::ports::{port} for Other {{}}\n")
                self.reports(f"crates/app/src/planted.rs:2: `{port}` is implemented here")

    def test_each_line_of_the_list_of_places_is_needed(self) -> None:
        for place in proofs.PORT_PLACES:
            with self.subTest(file=place.file):
                others = tuple(other for other in proofs.PORT_PLACES if other != place)
                found = self.problems(others)
                self.assertEqual(1, len(found), found)
                self.assertIn(f"{place.file}:", found[0])
                self.assertIn(f"`{place.port}` is implemented here", found[0])

    def test_an_example_that_is_not_listed_implements_no_port(self) -> None:
        self.write({"crates/testkit/examples/another.rs": "impl Ports for Borrowed<'_> {}\n"})
        self.reports("crates/testkit/examples/another.rs:1: `Ports` is implemented here")

    def test_a_listed_place_implements_its_own_port_only(self) -> None:
        self.change("workers/adapters/src/bucket.rs", "Published {}\n", "Published {}\nimpl Ports for Published {}\n")
        self.reports("workers/adapters/src/bucket.rs:2: `Ports` is implemented here")

    def test_an_implementation_is_found_however_its_header_is_written(self) -> None:
        for header in (
            "impl<'a> Bucket for Held<'a>",
            "impl<F: Fn(u8) -> u8> Bucket for Held<F>",
            "impl<T: Into<[u8; 4]>> Bucket for Held<T>",
            "impl Bucket\n    // for the run\n    for Held",
            "impl<T> Bucket\nfor T",
        ):
            with self.subTest(header=header):
                self.implemented(header + " {}\n")
                self.reports("crates/app/src/planted.rs:1: `Bucket` is implemented here")

    def test_a_function_that_takes_or_returns_an_implementation_is_none(self) -> None:
        self.implemented(
            "fn open() -> impl Ports {\n    for x in all() {}\n}\n"
            "fn read(bucket: &impl Bucket) {\n    for x in all() {}\n}\n"
            "impl<B: Bucket> Display for Held<B> {}\n"
        )
        self.reports()

    def test_a_port_does_not_come_in_under_another_name(self) -> None:
        for port in ("Ports", "SqlExecutor", "Bucket"):
            with self.subTest(port=port):
                self.implemented(f"use teigdeig_app::ports::{port} as Other;\n")
                self.reports("crates/app/src/planted.rs:1: a port comes in under another name here")

    # ------------------------------------------------------------- the lints

    def test_the_workspace_forbids_unsafe(self) -> None:
        self.change("Cargo.toml", 'unsafe_code = "forbid"', 'unsafe_code = "deny"')
        self.reports('Cargo.toml: the workspace forbids `unsafe`')

    def test_a_crate_takes_the_lints_of_the_workspace(self) -> None:
        self.change("crates/core/Cargo.toml", "\n[lints]\nworkspace = true\n", "")
        self.reports("crates/core/Cargo.toml: a crate takes the lints of the workspace")

    def test_a_crate_that_sets_lints_of_its_own_is_refused(self) -> None:
        self.change("crates/core/Cargo.toml", "workspace = true", 'rust = { unsafe_code = "allow" }')
        self.reports("crates/core/Cargo.toml: a crate takes the lints of the workspace")

    # --------------------------------------------- what is compiled for tests

    def test_patch_c_product_code_in_a_file_named_tests_is_not_one_of_tests(self) -> None:
        self.write(
            {
                "crates/api/src/reach.rs": "pub mod tests;\n",
                "crates/api/src/reach/tests.rs": "fn for_anybody() {\n    authorize_operator();\n}\n",
            }
        )
        self.reports("crates/api/src/reach/tests.rs:2: `authorize_operator` is named here")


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
            # The Workers name their bindings as the listed numbers say.
            "workers/delivery/src/lib.rs": "fn fetch(env: Env) {\n    let bucket = env.bucket(PUBLISHED);\n}\n",
            "workers/studio/src/lib.rs": "fn variable(env: &Env) {\n    env.var(NAME);\n}\n",
            "workers/studio/src/platform.rs": (
                "use teigdeig_worker_adapters::bucket::Published;\n"
                "fn open(env: &Env) {\n    Database::bound(env, REGISTRY);\n"
                "    Database::bound(env, TENANT_DATA);\n    Published::bound(env, PUBLISHED);\n}\n"
            ),
            "workers/probe/src/lib.rs": (
                "fn open(env: &Env) {\n    env.var(ENVIRONMENT);\n    Database::bound(env, DATABASE);\n"
                "    Published::bound(env, BUCKET);\n    env.bucket(BUCKET);\n}\n"
            ),
            "workers/adapters/src/database.rs": (
                "fn bound(env: &Env, binding: &str) {\n    env.d1(binding).prepare(text);\n}\n"
            ),
            # The version of the runtime that the names of its methods were read from.
            "Cargo.lock": '[[package]]\nname = "worker"\nversion = "0.10.0"\n',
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
        self.reports("workers/delivery/src/lib.rs:3: `d1` stands after a point or `::` here")

    def test_asking_across_lines_is_found(self) -> None:
        self.change("workers/delivery/src/lib.rs", "}\n", '    let key = env\n        .secret("KEY");\n}\n')
        self.reports("the number of times `secret` stands after a point or `::` is 1 (lines [4]), and the number listed is 0")

    def test_asking_under_another_name_is_found(self) -> None:
        self.change("workers/delivery/src/lib.rs", "}\n", '    let e = &env;\n    e.var("ENVIRONMENT");\n}\n')
        self.reports("workers/delivery/src/lib.rs: the number of times `var` stands after a point or `::` is 1 (lines [4])")

    def test_asking_for_a_binding_by_type_is_found(self) -> None:
        self.change("workers/delivery/src/lib.rs", "}\n", '    env.get_binding::<D1Database>("REGISTRY");\n}\n')
        self.reports("workers/delivery/src/lib.rs:3: `get_binding` stands after a point or `::` here")


    def test_a_method_that_no_list_has_is_found_in_the_public_worker(self) -> None:
        self.change("workers/delivery/src/lib.rs", "}\n", "    env.something_new(\"X\");\n}\n")
        self.reports("workers/delivery/src/lib.rs:3: the public Worker asks for `something_new`")

    def test_patch_b_sql_as_text_in_the_studio(self) -> None:
        self.change(
            "workers/studio/src/lib.rs",
            "    env.var(NAME);\n}\n",
            "    env.var(NAME);\n}\n"
            'async fn mine(env: &Env) {\n    env.d1("REGISTRY")?\n        .prepare("UPDATE memberships SET role = 1");\n}\n',
        )
        self.reports(
            "workers/studio/src/lib.rs:5: `d1` stands after a point or `::` here",
            "workers/studio/src/lib.rs:6: `prepare` stands after a point or `::` here",
        )

    def test_patch_e_the_public_worker_asks_by_the_path_of_the_method(self) -> None:
        self.change("workers/delivery/src/lib.rs", "}\n", '}\nfn ask(env: &Env) -> bool {\n    Env::d1(env, "REGISTRY").is_ok()\n}\n')
        self.reports("workers/delivery/src/lib.rs:5: `d1` stands after a point or `::` here")

    def test_a_name_is_found_however_it_is_written(self) -> None:
        for written in (
            "env\n        .d1(NAME)",
            "env./* the registry */d1(NAME)",
            "env.r#d1(NAME)",
            "Env::\n        d1(env, NAME)",
            "<worker::Env>::d1(env, NAME)",
            "let open = Env::d1",
        ):
            with self.subTest(written=written):
                self.write({"workers/studio/src/planted.rs": f"fn open(env: &Env) {{\n    {written};\n}}\n"})
                self.reports("`d1` stands after a point or `::` here")

    def test_a_name_that_is_a_word_of_ordinary_things_is_left_alone(self) -> None:
        self.write(
            {
                "workers/studio/src/planted.rs": (
                    "use worker::d1::D1Database;\nuse teigdeig_worker_adapters::bucket::Published;\n"
                    "/// Says `env.d1(name)`.\n"
                    "fn service(secret: u8, queue: &[u8]) {\n    let var = secret::read();\n"
                    '    let kv = "env.d1(x)";\n    let part = &queue[0..queue.len()];\n}\n'
                )
            }
        )
        self.reports()

    def test_one_more_use_than_is_listed_is_reported(self) -> None:
        self.change("workers/delivery/src/lib.rs", "}\n", "    env.bucket(PUBLISHED);\n}\n")
        self.reports(
            "workers/delivery/src/lib.rs: the number of times `bucket` stands after a point or `::` is 2 (lines [2, 3]), "
            "and the number listed is 1"
        )

    def test_one_use_fewer_than_is_listed_is_reported(self) -> None:
        self.change("workers/studio/src/lib.rs", "    env.var(NAME);\n", "")
        self.reports("workers/studio/src/lib.rs: the number of times `var` stands after a point or `::` is 0")

    def test_a_worker_that_is_listed_nowhere_names_no_binding(self) -> None:
        self.write({"workers/more/src/lib.rs": "fn ask(env: &Env) {\n    env.kv(NAME);\n}\n"})
        self.reports("workers/more/src/lib.rs: the number of times `kv` stands")

    def test_a_crate_may_have_methods_of_these_names(self) -> None:
        self.write({"crates/app/src/planted.rs": "fn run(database: &Store) {\n    database.prepare().var();\n}\n"})
        self.reports()

    def test_a_source_of_a_worker_outside_its_usual_folder_is_read(self) -> None:
        self.write({"workers/studio/extra.rs": "fn ask(env: &Env) {\n    env.d1(NAME);\n}\n"})
        self.reports("workers/studio/extra.rs:2: `d1` stands")

    # -------------------------------------------------- one configuration each

    def test_the_name_of_a_method_that_a_macro_is_handed_passes_this_check(self) -> None:
        # The rule about where a macro is defined refuses it (`placement`).
        self.write(
            {
                "workers/studio/src/planted.rs": (
                    "macro_rules! call {\n    ($e:expr, $m:ident) => {\n        $e.$m(X)\n    };\n}\n"
                    "fn open(env: &Env) { call!(env, d1); }\n"
                )
            }
        )
        self.reports()
        Planted.reports(self, placement.problems(self.root), "workers/studio/src/planted.rs:1: a macro is defined here")

    def test_another_version_of_the_runtime_is_refused(self) -> None:
        package = '[[package]]\nname = "worker"\nversion = "{}"\n'
        for lock, built_with in (
            (package.format("0.10.1"), "0.10.1"),
            (package.format("0.10.0") + package.format("0.11.0"), "0.10.0 and 0.11.0"),
            ('[[package]]\nname = "worker-sys"\nversion = "0.10.0"\n', "(none)"),
            ("version = 4\n", "(none)"),
            (None, "(none)"),
        ):
            with self.subTest(lock=lock):
                if lock is None:
                    self.remove("Cargo.lock")
                else:
                    self.write({"Cargo.lock": lock})
                found = bindings.problems(self.root)
                self.reports(f"Cargo.lock: the tree builds with worker {built_with}, and the lists of names")
                self.assertIn("read from 0.10.0. Read the methods of `Env` (src/env.rs)", found[0])

    def test_patch_f_a_second_configuration_file_is_refused(self) -> None:
        for name in (
            "workers/delivery/wrangler.json",
            "workers/studio/Wrangler.jsonc",
            "workers/probe/WRANGLER.TOML",
            "wrangler.toml",
            "workers/more/wrangler.jsonc",
            "docs/.hidden/wrangler.json",
            "crates/core/src/target/wrangler.toml",
        ):
            with self.subTest(name=name):
                self.write({name: "{}\n"})
                self.reports(f"{name}: a Worker has one configuration file")
                self.remove(name)

    def test_a_configuration_file_that_is_not_there_is_reported(self) -> None:
        self.remove("workers/probe/wrangler.jsonc")
        self.reports("workers/probe/wrangler.jsonc: cannot be read")


class Placement(Planted):
    def tree(self) -> dict[str, str]:
        return {
            "crates/core/src/lib.rs": "pub mod slug;\n",
            "crates/core/src/slug.rs": "pub fn parse() {}\n\n#[cfg(test)]\nmod tests;\n",
            "crates/core/src/slug/tests.rs": "#[test]\nfn it_parses() {}\n",
            "crates/core/src/slug/tests/long.rs": "#[test]\nfn it_parses_long_ones() {}\n",
            "workers/studio/src/lib.rs": "pub fn fetch() {}\n",
            "Cargo.toml": '[workspace]\nmembers = ["crates/*"]\n',
            "crates/core/Cargo.toml": (
                '[package]\nname = "core"\nbuild = false\n\n[dependencies]\nserde = { path = "../serde" }\n'
            ),
            # The one file that brings in text.
            "crates/testkit/src/sqlite.rs": 'pub const M: &str = include_str!("../../../m.sql");\n',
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
        self.reports("crates/core/src/lib.rs:3: `test` stands here")

    def test_an_asynchronous_test_in_a_worker_is_refused(self) -> None:
        self.write({"workers/studio/src/lib.rs": "#[tokio::test]\nasync fn it_works() {}\n"})
        self.reports("workers/studio/src/lib.rs:1: `test` stands here")

    def test_a_module_of_tests_inside_product_code_is_refused(self) -> None:
        self.write({"crates/core/src/slug.rs": "#[cfg(test)]\nmod tests {\n    #[test]\n    fn it_parses() {}\n}\n"})
        self.reports(
            "crates/core/src/slug.rs:1: `test` stands here",
            "crates/core/src/slug.rs:3: `test` stands here",
            "crates/core/src/slug.rs:1: a word that begins with `cfg` stands here",
        )

    def test_code_that_exists_for_tests_only_is_refused(self) -> None:
        self.write({"crates/core/src/slug.rs": "#[cfg(test)]\npub fn helper() {}\n\n#[cfg(test)]\nmod tests;\n"})
        self.reports(
            "crates/core/src/slug.rs:1: `test` stands here",
            "crates/core/src/slug.rs:1: a word that begins with `cfg` stands here",
        )

    def test_code_of_the_product_does_not_ask_whether_it_is_under_test(self) -> None:
        # Each with the line on which the word stands. rustc 1.101.0 takes
        # every one of them.
        for written, line in (
            # The attribute of a test.
            ("#[ test ]\nfn it() {}", 1),
            ("#[/* a */ test]\nfn it() {}", 1),
            ("#[::core::prelude::v1::test]\nfn it() {}", 1),
            ("#[tokio::test]\nasync fn it() {}", 1),
            ("#[cfg_attr(all(), test)]\nfn it() {}", 1),
            ("#[cfg_attr(all(), ::core::prelude::v1::test)]\nfn it() {}", 1),
            ("#[cfg_attr(all(), allow(unused), test)]\nfn it() {}", 1),
            # A `cfg`, over anything but the declaration of a module.
            ("#[cfg(test)] pub fn helper() {}", 1),
            ("#[cfg(all(test, unix))]\npub fn helper() {}", 1),
            ("#[cfg(all(unix, any(test)))]\nmod fixtures;", 1),
            ("#[cfg(not(test))]\npub fn helper() {}", 1),
            ("#[cfg_attr(all(), cfg(test))]\npub fn helper() {}", 1),
            ("#![cfg(test)]", 1),
            ("#[cfg(test)]\nmod fixtures {}", 1),
            ("#[cfg(test)]\n#[allow(unused)]\nmod fixtures;", 1),
            # A `cfg` that `cfg_attr` hands over, and anything else that it does.
            ("#[cfg_attr(test, cfg(false))]\npub fn helper() {}", 1),
            ("#[cfg_attr(not(test), cfg(false))]\npub fn helper() {}", 1),
            ("#[cfg_attr(all(), cfg_attr(test, cfg(false)))]\npub fn helper() {}", 1),
            ("#[cfg_attr(test, derive(Default))]\npub struct S;", 1),
            # In code.
            ("fn f() -> bool { cfg!(test) }", 1),
            ("fn f() -> bool { cfg![test] }", 1),
            ("fn f() -> bool { cfg!{test} }", 1),
            ("fn f() -> bool { cfg!(any(not(unix), all(test, unix))) }", 1),
            ("fn f() -> bool { ::core::cfg!(test) }", 1),
            ("cfg_select! {\n    test => {}\n    _ => {}\n}", 2),
            ("core::cfg_select! {\n    test => {}\n    _ => {}\n}", 2),
            # Under another name.
            ("use core::prelude::v1::test as check;\n#[check]\nfn it() {}", 1),
            ("use core::prelude::v1::{assert as _, test as check};\n#[check]\nfn it() {}", 1),
            ("pub mod a { pub use core::prelude::v1::test as check; }\n#[a::check]\nfn it() {}", 1),
            ("use core::cfg as only;\nfn f() -> bool { only!(test) }", 2),
            ("use core::prelude::v1 as p;\n#[p::test]\nfn it() {}", 2),
            # As a name: the word is refused, not what it is used for.
            ("pub fn test() {}", 1),
            ("pub fn f(r#test: u8) {}", 1),
        ):
            with self.subTest(written=written):
                self.write({"crates/core/src/planted.rs": written + "\n"})
                # The rule about `cfg` is left aside, so that what is seen is
                # that the word `test` alone is enough.
                found = placement.problems(self.root, condition_word=())
                Planted.reports(self, found, f"crates/core/src/planted.rs:{line}: `test` stands here")

    def test_what_is_not_the_word_is_left_alone(self) -> None:
        self.write(
            {
                "crates/core/src/planted.rs": (
                    '#[serde(rename = "test")]\npub const A: &str = "#[cfg(test)] test";\n'
                    'pub const B: &str = r#"cfg!(test)"#;\n'
                    "// cfg!(test)\n/* #[test] /* test */ test */\n/// A test.\n"
                    "pub fn test_support(tests: u8, attest: u8) -> u8 {\n    tests + attest\n}\n"
                    "#[cfg(test)]\nmod fixtures;\n"
                    "#[cfg(test)]\npub(in crate::slug) mod more_fixtures;\n"
                ),
                # A file of tests may say it however it likes.
                "crates/core/src/slug/tests.rs": (
                    "use core::prelude::v1::test as check;\n#[check]\nfn it() { assert!(cfg!(test)) }\n"
                    "#[cfg_attr(test, allow(unused))]\nfn test() {}\n"
                ),
            }
        )
        self.reports()

    # ------------------------------------------ the same code in every build

    def test_code_of_the_product_is_compiled_on_no_condition(self) -> None:
        # Each with the line on which the word stands. rustc 1.101.0 takes
        # every one of them.
        for written, line in (
            ("#[cfg(debug_assertions)]\npub fn helper() {}", 1),
            ("#[cfg(not(debug_assertions))]\nmod fixtures;", 1),
            ('#[cfg(feature = "fake")]\npub fn helper() {}', 1),
            ('#[cfg(target_arch = "wasm32")]\nmod wasm;', 1),
            ("#![cfg(unix)]", 1),
            ("#[r#cfg(unix)]\npub fn helper() {}", 1),
            ("#[cfg_attr(debug_assertions, derive(Debug))]\npub struct S;", 1),
            ("#[cfg_attr(all(), allow(unused))]\npub fn c() {}", 1),
            ("fn f() -> bool { cfg!(debug_assertions) }", 1),
            ('fn f() -> bool { ::core::cfg!(target_os = "linux") }', 1),
            ("fn f() {}\ncfg_select! {\n    unix => {}\n    _ => {}\n}", 2),
            ("use core::cfg as only;", 1),
        ):
            with self.subTest(written=written):
                self.write({"crates/core/src/planted.rs": written + "\n"})
                # `debug_assertions` is also a word that begins with
                # `debug_assert`.
                also = (
                    [f"crates/core/src/planted.rs:{line}: a word that begins with `debug_assert` stands here"]
                    if "debug_assert" in written
                    else []
                )
                self.reports(f"crates/core/src/planted.rs:{line}: a word that begins with `cfg` stands here", *also)

    def test_code_of_the_product_asserts_in_every_build_or_not_at_all(self) -> None:
        for written in (
            "fn f(a: u8) { debug_assert!(a > 0); }",
            "fn f(a: u8) { debug_assert_eq!(a, 1); }",
            "fn f(a: u8) { debug_assert_ne!(a, 1); }",
            "fn f(a: u8) { ::core::debug_assert!(a > 0); }",
            "use core::debug_assert as check;",
        ):
            with self.subTest(written=written):
                self.write({"crates/core/src/planted.rs": written + "\n"})
                self.reports("crates/core/src/planted.rs:1: a word that begins with `debug_assert` stands here")

    def test_what_is_the_same_in_every_build_is_left_alone(self) -> None:
        self.write(
            {
                "crates/core/src/planted.rs": (
                    'pub const A: &str = "cfg!(unix) debug_assert!(false)";\n'
                    "// cfg!(unix)\n/* debug_assert!(false) */\n/// cfg\n"
                    "pub fn config(my_cfg: u8, not_a_debug_assert: u8) {\n"
                    "    assert!(my_cfg > 0);\n    assert_eq!(not_a_debug_assert, 0);\n}\n"
                    "pub fn lifetime<'cfg>(a: &'cfg str) -> &'cfg str { a }\n"
                    "#[cfg(test)]\nmod fixtures;\n"
                ),
                "crates/core/src/slug/tests.rs": (
                    "#[cfg(debug_assertions)]\nfn only() { debug_assert!(cfg!(unix)) }\n"
                ),
                # Features of crates that are not of this tree.
                "Cargo.toml": (
                    '[workspace]\nmembers = ["crates/*"]\n\n[workspace.dependencies]\n'
                    'serde = { version = "1", features = ["derive"] }\nserde_json = "1"\n'
                ),
                "crates/more/Cargo.toml": (
                    '[package]\nname = "more"\n\n[dependencies]\n'
                    'serde = { workspace = true, features = ["rc"] }\n'
                    'serde_json = { workspace = true, features = ["raw_value"] }\n'
                    'worker = { version = "0.10.0", features = ["d1"] }\n'
                    "core = { workspace = true }\n"
                ),
                # The test kit is no part of the product.
                "crates/testkit/Cargo.toml": '[package]\nname = "testkit"\n\n[features]\ncompile-fail = []\n',
            }
        )
        self.reports()

    def test_a_crate_of_the_product_declares_no_feature(self) -> None:
        for name in ("crates/more/Cargo.toml", "workers/studio/Cargo.toml"):
            with self.subTest(name=name):
                self.write({name: '[package]\nname = "more"\n\n[features]\nfake = []\n'})
                self.reports(f"{name}: has [features]")
                self.remove(name)

    def test_no_crate_of_the_tree_is_given_features(self) -> None:
        manifest = "crates/more/Cargo.toml"
        head = '[package]\nname = "more"\n\n'
        given = 'features = ["fake"]'
        for table, written in (
            # By a path, wherever it leads.
            ("dependencies", f'[dependencies]\nthing = {{ path = "../thing", {given} }}\n'),
            # By the name of a crate of the tree.
            ("dev-dependencies", f'[dev-dependencies]\ncore = {{ version = "1", {given} }}\n'),
            ("build-dependencies", f'[build-dependencies]\nother = {{ package = "core", {given} }}\n'),
            ("dependencies", f'[dependencies.core]\nworkspace = true\n{given}\n'),
            ("target.cfg(unix).dependencies", f'[target."cfg(unix)".dependencies]\ncore = {{ {given} }}\n'),
        ):
            with self.subTest(written=written):
                self.write({manifest: head + written})
                self.reports(f"{manifest}: [{table}] gives features to ")
        self.remove(manifest)

    def test_a_feature_is_not_given_through_the_workspace(self) -> None:
        # Where the workspace says it, and where a crate adds to what the
        # workspace says of a crate that it lists under another name.
        self.write(
            {
                "Cargo.toml": (
                    '[workspace]\nmembers = ["crates/*"]\n\n[workspace.dependencies]\n'
                    'short = { path = "crates/core" }\nthing = { path = "crates/thing", features = ["fake"] }\n'
                ),
                "crates/testkit/Cargo.toml": (
                    '[package]\nname = "testkit"\n\n[dev-dependencies]\n'
                    'short = { workspace = true, features = ["fake"] }\n'
                ),
            }
        )
        self.reports(
            "Cargo.toml: [workspace.dependencies] gives features to thing",
            "crates/testkit/Cargo.toml: [dev-dependencies] gives features to short",
        )

    # ------------------------------------------------- where a macro is defined

    def test_a_macro_is_defined_only_in_the_files_that_are_listed(self) -> None:
        for name in ("crates/core/src/macros.rs", "crates/core/src/id.rs", "crates/app/src/statements.rs"):
            with self.subTest(name=name):
                self.write({name: "macro_rules! twice {\n    () => {};\n}\n"})
                self.reports()
                self.remove(name)
        for written in (
            "macro_rules! twice {\n    () => {};\n}",
            "#[proc_macro]\npub fn twice(input: TokenStream) -> TokenStream { input }",
            "#[proc_macro_derive(Twice)]\npub fn twice(input: TokenStream) -> TokenStream { input }",
        ):
            with self.subTest(written=written):
                self.write({"crates/core/src/planted.rs": written + "\n"})
                self.reports("crates/core/src/planted.rs:1: a macro is defined here")

    def test_what_a_macro_puts_together_passes_the_other_rules(self) -> None:
        # So it is the definition that is refused. Each was compiled by rustc
        # 1.101.0.
        for written in (
            # An attribute, handed over whole.
            'macro_rules! at {\n    (let $a:meta) => {\n        #[$a]\n        mod elsewhere;\n    };\n}\n'
            'at!(let path = "elsewhere.rs");',
            # `include`, as a name.
            'macro_rules! bring {\n    ($m:ident) => {\n        $m!("other.rs");\n    };\n}\nbring!(include);',
            # A port, with its `impl`.
            "macro_rules! imp {\n    ($t:ident) => {\n        impl $t for Held {}\n    };\n}\nimp!(Ports);",
        ):
            with self.subTest(written=written):
                self.write({"crates/core/src/planted.rs": written + "\n"})
                self.reports("crates/core/src/planted.rs:1: a macro is defined here")

    def test_tests_of_nothing_are_refused(self) -> None:
        self.write({"crates/core/src/id/tests.rs": "#[test]\nfn it_parses() {}\n"})
        self.reports(
            "crates/core/src/id/tests.rs: there is no crates/core/src/id.rs that it tests",
            # No module declares it for tests, so it is not one of tests.
            "crates/core/src/id/tests.rs:1: `test` stands here",
        )

    def test_a_working_copy_inside_a_folder_named_tests_is_still_checked(self) -> None:
        inside = self.root / "tests" / "copy"
        (inside / "crates/core/src").mkdir(parents=True)
        (inside / "crates/core/src/lib.rs").write_text("#[test]\nfn it_works() {}\n", encoding="utf-8")
        Planted.reports(self, placement.problems(inside), "crates/core/src/lib.rs:1: `test` stands here")


    # --------------------------------------------- what is compiled for tests

    def test_a_module_of_tests_is_compiled_for_tests_only(self) -> None:
        for written in (
            "pub mod tests;",
            "mod tests {}",
            "#[cfg(test)]\nmod other;\nmod tests;",
            "#[cfg(any(test, unix))]\nmod tests;",
            "// #[cfg(test)]\nmod r#tests;",
        ):
            with self.subTest(written=written):
                self.write({"crates/core/src/planted.rs": written + "\n"})
                last = len(written.split("\n"))
                # A `cfg` that names `test` beside something else is also not
                # the one form in which the word may stand.
                also = (
                    [
                        "crates/core/src/planted.rs:1: `test` stands here",
                        "crates/core/src/planted.rs:1: a word that begins with `cfg` stands here",
                    ]
                    if "any(" in written
                    else []
                )
                self.reports(f"crates/core/src/planted.rs:{last}: `mod tests` without `#[cfg(test)]` over it", *also)

    def test_who_sees_a_module_of_tests_does_not_matter(self) -> None:
        for written in (
            "#[cfg(test)]\npub mod tests;",
            "#[cfg(test)]\npub(crate) mod tests;",
            "#[rustfmt::skip]\n#[cfg(test)]\nmod tests;",
        ):
            with self.subTest(written=written):
                self.write({"crates/core/src/planted.rs": written + "\n"})
                self.reports()

    def test_a_tests_file_that_is_declared_for_every_build_is_product_code(self) -> None:
        self.change("crates/core/src/slug.rs", "#[cfg(test)]\nmod tests;", "pub mod tests;")
        self.reports(
            "crates/core/src/slug.rs:3: `mod tests` without `#[cfg(test)]` over it",
            "crates/core/src/slug/tests.rs:1: `test` stands here",
            "crates/core/src/slug/tests/long.rs:1: `test` stands here",
        )

    def test_a_folder_of_tests_that_no_module_declares_holds_product_code(self) -> None:
        self.write({"crates/core/tests/outside.rs": "#[test]\nfn it_works() {}\n"})
        self.reports("crates/core/tests/outside.rs:1: `test` stands here")

    # ------------------------------------------------- how code comes in

    def brought_in(self, text: str, name: str = "crates/core/src/planted.rs") -> list[str]:
        self.write({name: text + "\n"})
        # Some forms are handed over by a `cfg_attr`: the rule about `cfg` is
        # left aside, so that the way of bringing in code is what is seen.
        return placement.problems(self.root, condition_word=())

    def test_every_way_of_writing_a_path_attribute_is_found(self) -> None:
        # Each of these was compiled by rustc 1.101.0, which took the other file.
        for written in (
            '#[path = "other.rs"]\nmod m;',
            '#[path="other.rs"]mod m;',
            '# [path = "other.rs"]\nmod m;',
            '#\n[\npath\n=\n"other.rs"\n]\nmod m;',
            '#[/* a */ path /* b */ = /* c */ "other.rs"]\nmod m;',
            '#[ // a\n path // b\n = // c\n "other.rs"]\nmod m;',
            '#[ /* a /* b */ c */ path = "other.rs"]\nmod m;',
            '#/* a */[path = "other.rs"]\nmod m;',
            '#[path = r"other.rs"]\nmod m;',
            '#[path = r#"other.rs"#]\nmod m;',
            '#[r#path = "other.rs"]\nmod m;',
            '#[cfg_attr(all(), path = "other.rs")]\nmod m;',
            '#[cfg_attr(all(), allow(unused), path = "other.rs")]\nmod m;',
            '#[cfg_attr(all(), cfg_attr(all(), path = "other.rs"))]\nmod m;',
            'mod outer {\n    #![path = "."]\n    pub mod other;\n}',
            'macro_rules! mk { ($p:literal) => { #[path = $p] mod m; } }\nmk!("other.rs");',
            'macro_rules! mk { ($a:meta) => { #[$a] mod m; } }\nmk!(path = "other.rs");',
            'macro_rules! mk { ($a:meta) => { #[$a] mod m; } }\nmk!{path = "other.rs"}',
            'macro_rules! mk { ($($t:tt)*) => { #[$($t)*] mod m; } }\nmk!(path = "other.rs");',
            'macro_rules! mk { ($n:ident) => { #[$n = "other.rs"] mod m; } }\nmk!(path);',
        ):
            with self.subTest(written=written):
                # A macro is planted where one may be defined, so that the
                # rule about macros is not what finds it.
                planted = "crates/core/src/macros.rs" if "macro_rules" in written else "crates/core/src/planted.rs"
                found = self.brought_in(written, planted)
                self.remove(planted)
                self.assertTrue(found, "not found")
                self.assertTrue(all("`path = …` says where a module is read from" in line for line in found), found)

    def test_every_way_of_writing_include_is_found(self) -> None:
        for written in (
            'mod m { include!("other.rs"); }',
            'mod m { include!{"other.rs"} }',
            'mod m { include!["other.rs"]; }',
            'mod m { core::include!("other.rs"); }',
            'mod m { ::std::include!("other.rs"); }',
            'mod m { include /* a */ ! /* b */ ("other.rs"); }',
            'mod m { r#include!("other.rs"); }',
            'use std::{include as bring};\nmod m { crate::bring!("other.rs"); }',
        ):
            with self.subTest(written=written):
                self.write({"crates/core/src/planted.rs": written + "\n"})
                self.reports("crates/core/src/planted.rs:1: `include!` brings in code")

    def test_what_only_looks_like_one_of_these_is_left_alone(self) -> None:
        for written in (
            'fn f() { let path = "/x"; let mut path = "/y"; path == "/z"; }',
            'fn f(a: &mut A) { a.path = "/x"; let path = request.path(); }',
            'const S: &str = "#[path = \\"x.rs\\"] include!(\\"x\\")";',
            'const S: &str = r#"#[path = "x.rs"] include!("x") "#;',
            '// #[path = "x.rs"] include!("x")',
            '/* #[path = "x.rs"] /* include!("x") */ still a comment: include!("x") */',
            "fn includes(include: bool) {}",
        ):
            with self.subTest(written=written):
                self.assertEqual(self.brought_in(written), [])

    def test_reading_goes_on_after_what_holds_a_quote_or_a_mark(self) -> None:
        for first in (
            "const Q: char = '\"';",
            "const Q: u8 = b'\\'';",
            "const Q: char = '\\u{22}';",
            "fn f<'a>(x: &'a str) {}",
            'const Q: &str = "// not a comment";',
            'const Q: &str = "/* nor this one";',
            'const Q: &[u8] = br#"a " quote"#;',
            'const Q: &str = "a \\" quote";',
            'const Q: &str = "ends in a backslash \\\\";',
        ):
            with self.subTest(first=first):
                self.write({"crates/core/src/planted.rs": first + '\ninclude!("other.rs");\n'})
                self.reports("crates/core/src/planted.rs:2: `include!` brings in code")

    def test_a_source_that_is_not_under_src_is_read(self) -> None:
        self.write({"crates/core/extra.rs": 'include!("other.rs");\n'})
        self.reports("crates/core/extra.rs:1: `include!` brings in code")

    def test_patch_d_a_source_outside_src_brought_in_by_its_path(self) -> None:
        self.write(
            {
                "crates/api/extra.rs": "pub fn for_anybody() {}\n",
                "crates/api/src/lib.rs": '#[path = "../extra.rs"]\npub mod reach;\n',
            }
        )
        self.reports("crates/api/src/lib.rs:1: `path = …` says where a module is read from")

    def test_text_is_brought_in_only_where_it_is_listed(self) -> None:
        self.write({"crates/core/src/planted.rs": 'const A: &str = include_str!("a.txt");\n'})
        self.reports("crates/core/src/planted.rs:1: text is brought in here")

    def test_a_manifest_says_for_no_target_where_its_source_is(self) -> None:
        for kind in ("lib", "bin", "test", "example", "bench"):
            with self.subTest(kind=kind):
                table = "[lib]" if kind == "lib" else f"[[{kind}]]"
                self.write({"crates/more/Cargo.toml": f'[package]\nname = "more"\n\n{table}\npath = "other.rs"\n'})
                self.reports(f"crates/more/Cargo.toml: [{kind}] says where its source is")

    def test_a_manifest_names_no_build_script(self) -> None:
        self.change("crates/core/Cargo.toml", "build = false", 'build = "make.rs"')
        self.reports("crates/core/Cargo.toml: names a build script")

    def test_a_crate_has_no_build_script(self) -> None:
        self.write({"crates/core/build.rs": "fn main() {}\n"})
        self.reports("crates/core/Cargo.toml: has a build script, build.rs, beside it")

    def test_a_module_may_be_named_build(self) -> None:
        self.write({"crates/core/src/build.rs": "pub fn it() {}\n"})
        self.reports()

    def test_what_the_builds_and_the_tools_make_is_not_the_tree(self) -> None:
        for folder in ("target", "node_modules", ".git", ".tools", content.PRIVATE_FOLDER):
            with self.subTest(folder=folder):
                self.write({f"{folder}/made.rs": 'include!("other.rs");\n'})
                self.reports()

    def test_a_deeper_folder_of_such_a_name_is_the_tree(self) -> None:
        for folder in ("target", "node_modules", ".git", ".tools", content.PRIVATE_FOLDER):
            with self.subTest(folder=folder):
                name = f"crates/core/src/{folder}/planted.rs"
                self.write({name: 'include!("other.rs");\n'})
                self.reports(f"{name}:1: `include!` brings in code")
                self.remove(name)

    def test_a_folder_that_is_a_link_is_refused(self) -> None:
        self.write({"elsewhere/notes.md": "notes\n"})
        (self.root / "crates/core/src/linked").symlink_to(self.root / "elsewhere", target_is_directory=True)
        self.reports("crates/core/src/linked: a folder that is a link is not looked into")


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


    def test_a_range_that_both_files_write_is_refused(self) -> None:
        for name in ("package.json", "package-lock.json"):
            self.change(name, '"5.20261217.1"', '"5.x"')
        self.reports("package.json: miniflare must be one exact version that the lock file has (5.x / 5.x)")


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
            "crates/api/src/route.rs": (
                'fn rest(path: &str) -> Option<&str> { path.strip_prefix("/v0/") }\n#[cfg(test)]\nmod tests;\n'
            ),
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

    def test_a_release_lists_every_file_of_the_schemas(self) -> None:
        self.write({"schemas/article-2.txt": "schema: article\nversion: 2\n"})
        self.reports("schemas/article-2.txt: the version 0.10.0 has no suffix, so this is a release, and the file is not")

    def test_between_releases_a_new_version_of_a_schema_may_come(self) -> None:
        self.on_the_way()
        self.write({"schemas/article-2.txt": "schema: article\nversion: 2\n"})
        self.reports()

    def test_what_was_released_stays_listed(self) -> None:
        # A release adds to the lists. Nothing leaves them.
        for name, listed in (
            ("migrations/registry/0001_registry.sql", release.RELEASED_MIGRATIONS),
            ("migrations/tenant-data/0001_content.sql", release.RELEASED_MIGRATIONS),
            ("schemas/article-1.txt", release.RELEASED_SCHEMAS),
            ("schemas/event-1.txt", release.RELEASED_SCHEMAS),
        ):
            with self.subTest(name=name):
                self.assertEqual(listed.get(name, ("gone", ""))[0], "0.1.0")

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

    def test_a_file_that_only_looks_like_one_of_tests_is_read(self) -> None:
        self.write({"crates/api/src/reach/tests.rs": 'const NEXT: &str = "/v1/tenants";\n'})
        self.reports("crates/api/src/reach/tests.rs:1: the studio's interface for programs is named in version 1")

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


    def test_a_workflow_in_a_file_of_the_other_ending_is_read(self) -> None:
        self.write({".github/workflows/more.yaml": "permissions:\n  contents: read\njobs:\n  - uses: a/b@v1\n"})
        self.reports(".github/workflows/more.yaml: the action a/b@v1 is not named by its commit")

    def test_a_token_that_may_do_nothing_holds(self) -> None:
        self.change(".github/workflows/ci.yml", "contents: read", "contents: read\n  packages: none")
        self.reports()


class Book(Planted):
    def tree(self) -> dict[str, str]:
        top = ("README.md", "LICENSE", "NOTICE", "ROADMAP.md", "CHANGELOG.md", "CONTRIBUTING.md", "SECURITY.md")
        files = {name: f"{name}\n" for name in top}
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


    def test_a_file_at_the_top_is_missed_whichever_it_is(self) -> None:
        for name in ("README.md", "LICENSE", "NOTICE", "ROADMAP.md", "CHANGELOG.md", "CONTRIBUTING.md"):
            with self.subTest(name=name):
                self.remove(name)
                self.reports(f"{name}: is missing")
                self.write({name: "back\n"})

    def test_a_record_may_be_in_any_of_the_states(self) -> None:
        for state in ("Proposed", "Accepted", "Deferred", "Rejected", "Superseded"):
            with self.subTest(state=state):
                self.write({"docs/src/adr/0002-language.md": f"# 0002 — The language\n\n**Status.** {state}\n"})
                self.reports()

    def test_a_record_without_a_line_of_state_is_reported(self) -> None:
        self.change("docs/src/adr/0002-language.md", "**Status.** Proposed\n", "")
        self.reports("docs/src/adr/0002-language.md: needs a line `**Status.**`")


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


    def test_a_folder_that_is_named_like_an_rfc_is_reported(self) -> None:
        self.write({"rfcs/draft/008-folder.md/inside.md": "# Inside\n"})
        self.reports("rfcs/draft/008-folder.md: an RFC is a file named NNN-words.md")

    def test_a_link_to_the_web_or_to_an_address_is_not_followed(self) -> None:
        self.change(
            "rfcs/handoffs/001-foundation/01-reading.md",
            "# Unit 1\n",
            "# Unit 1\n\n[web](https://example.com/x) and [mail](mailto:someone@example.com)\n",
        )
        self.reports()

    def test_a_loose_file_among_the_handoffs_is_reported(self) -> None:
        self.write({"rfcs/handoffs/notes.md": "# Notes\n"})
        self.reports("rfcs/handoffs/notes.md: a handoff is a folder named after its RFC")


class Content(Planted):
    def tree(self) -> dict[str, str]:
        return {
            "README.md": "Write to someone@example.com, or to 192.0.2.7, or run it on 127.0.0.1:8787.\n",
            "docs/notes.md": "The digest 0f:1e is short, and version 1.101.0 is no address.\n",
            # A version in a file that a tool writes may look like an address.
            "Cargo.lock": 'name = "windows-sys"\nversion = "' + ".".join(["10", "52", "0", "6"]) + '"\n',
            "package-lock.json": '{"version": "' + ".".join(["10", "52", "0", "7"]) + '"}\n',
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


    def test_what_git_would_commit_is_read(self) -> None:
        home = "in /ho" + "me/somebody/work\n"
        self.write({".gitignore": "ignored.md\n", "tracked.md": home, "untracked.md": home, "ignored.md": home})
        # Nothing of the settings of whoever runs this counts.
        alone = {"GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1"}
        with mock.patch.dict(os.environ, alone):
            for command in (["init", "--quiet"], ["add", "tracked.md"]):
                subprocess.run(["git", *command], cwd=self.root, check=True, capture_output=True)
            found = content.problems(self.root)
        Planted.reports(self, found, "tracked.md:1: a home directory", "untracked.md:1: a home directory")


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


class Alternatives(Planted):
    """Every alternative of a pattern that forbids, with its sample (RFC 003,
    part B, rule 5): reported as it is, and no longer when its own
    alternative is left out. So an alternative that another one covers, or
    that matches nothing, fails."""

    def tree(self) -> dict[str, str]:
        return Bindings.tree(self)  # type: ignore[arg-type]

    config = staticmethod(Bindings.config)

    def each(self, forms: tuple[Alternative, ...], run, planted_at: str = "") -> None:
        self.assertTrue(forms)
        for at, one in enumerate(forms):
            with self.subTest(sample=one.sample):
                # A check of names of files is given the name to plant.
                name = planted_at or one.sample
                self.write({name: one.sample + "\n"})
                about = lambda found: [line for line in found if line.startswith(f"{name}:")]
                self.assertTrue(about(run(forms)), "the sample is not reported")
                self.assertEqual(about(run(forms[:at] + forms[at + 1 :])), [], "reported without its alternative")
                self.remove(name)

    def scanned(self, **with_) -> list[str]:
        return content.scan(sorted(path for path in self.root.rglob("*") if path.is_file()), self.root, **with_)

    def test_names_of_files_that_hold_secrets(self) -> None:
        self.each(content.FORBIDDEN_NAMES, lambda forms: self.scanned(names=forms))

    def test_what_a_line_may_not_hold(self) -> None:
        for at, (what, forms) in enumerate(content.PATTERNS):
            with self.subTest(what=what):
                patterns = lambda left: (*content.PATTERNS[:at], (what, left), *content.PATTERNS[at + 1 :])
                self.each(forms, lambda left: self.scanned(patterns=patterns(left)), "docs/planted.md")

    def test_the_word_that_asks_for_tests(self) -> None:
        run = lambda forms: placement.problems(self.root, test_word=forms)
        self.each(placement.TEST_WORD, run, "crates/core/src/planted.rs")

    def test_ways_of_bringing_in_code(self) -> None:
        for at, refused in enumerate(placement.BRINGS_IN_CODE):
            with self.subTest(why=refused.why):
                every = placement.BRINGS_IN_CODE
                code = lambda left: (*every[:at], placement.Refused(refused.why, left), *every[at + 1 :])
                # Some samples are macros: the rule about where one is
                # defined is left aside, so that each form is tried alone.
                run = lambda left: placement.problems(self.root, code_forms=code(left), macro_forms=())
                self.each(refused.forms, run, "crates/core/src/planted.rs")

    def test_ways_of_bringing_in_text(self) -> None:
        run = lambda forms: placement.problems(self.root, text_forms=forms)
        self.each(placement.BRINGS_IN_TEXT, run, "crates/core/src/planted.rs")

    def test_the_word_that_compiles_on_a_condition(self) -> None:
        run = lambda forms: placement.problems(self.root, condition_word=forms)
        self.each(placement.CONDITION_WORD, run, "crates/core/src/planted.rs")

    def test_the_assertion_that_one_build_leaves_out(self) -> None:
        run = lambda forms: placement.problems(self.root, debug_assertion=forms)
        self.each(placement.DEBUG_ASSERTION, run, "crates/core/src/planted.rs")

    def test_ways_of_defining_a_macro(self) -> None:
        run = lambda forms: placement.problems(self.root, macro_forms=forms)
        self.each(placement.DEFINES_MACRO, run, "crates/core/src/planted.rs")

    def test_what_stands_before_a_name(self) -> None:
        run = lambda forms: bindings.problems(self.root, before=forms)
        self.each(bindings.BEFORE, run, "workers/studio/src/planted.rs")

    def test_names_that_no_worker_writes(self) -> None:
        run = lambda forms: bindings.problems(self.root, never=forms)
        self.each(bindings.NEVER, run, "workers/studio/src/planted.rs")

    def test_names_under_which_a_binding_is_taken(self) -> None:
        def run(forms: tuple[Alternative, ...]) -> list[str]:
            kept = {one.pattern for one in forms}
            namings = {
                name: {word: count for word, count in words.items() if word in kept}
                for name, words in bindings.NAMINGS.items()
            }
            return bindings.problems(self.root, named=forms, namings=namings)

        self.each(bindings.NAMED, run, "workers/studio/src/planted.rs")

    def test_what_else_the_public_worker_asks(self) -> None:
        run = lambda forms: bindings.problems(self.root, asked=forms)
        self.each(bindings.ASKED, run, "workers/delivery/src/planted.rs")

    def test_no_alternative_is_left_out_unnoticed(self) -> None:
        # One more is a line here too; one fewer is noticed.
        self.assertEqual(
            (
                len(content.FORBIDDEN_NAMES),
                [(what, len(forms)) for what, forms in content.PATTERNS],
                len(placement.TEST_WORD),
                len(placement.CONDITION_WORD),
                len(placement.DEBUG_ASSERTION),
                len(placement.DEFINES_MACRO),
                [len(refused.forms) for refused in placement.BRINGS_IN_CODE],
                len(placement.BRINGS_IN_TEXT),
                len(bindings.BEFORE),
                len(bindings.NEVER),
                len(bindings.NAMED),
                len(bindings.ASKED),
            ),
            (
                12,
                [
                    ("a home directory", 3),
                    ("the private working folder", 1),
                    ("a hardware address", 1),
                    ("a private key", 1),
                    ("something shaped like a token", 11),
                ],
                1,
                1,
                1,
                2,
                [3, 2],
                4,
                2,
                8,
                17,
                1,
            ),
        )


CHECKS_FOLDER = os.path.dirname(__file__)


def reporting_lines(path: str) -> list[tuple[int, int]]:
    """The first and last line of every statement of a check that reports a
    problem: one that adds to a list named `found` (`found.append`,
    `found.extend`, `found +=`), or one that returns a list written out with
    something in it, alone or added to another (`return [...]`,
    `return found + [...]`). The checks name their list of problems `found`,
    and use the name for nothing else."""

    def reports(node: ast.AST) -> bool:
        if isinstance(node, ast.Expr) and isinstance(node.value, ast.Call):
            called = node.value.func
            return (
                isinstance(called, ast.Attribute)
                and called.attr in ("append", "extend", "insert")
                and isinstance(called.value, ast.Name)
                and called.value.id == "found"
            )
        if isinstance(node, ast.AugAssign):
            return isinstance(node.target, ast.Name) and node.target.id == "found"
        if isinstance(node, ast.Return) and node.value is not None:
            parts = [node.value.left, node.value.right] if isinstance(node.value, ast.BinOp) else [node.value]
            return any(isinstance(part, ast.List) and part.elts for part in parts)
        return False

    tree = ast.parse(Path(path).read_text(encoding="utf-8"))
    return [(node.lineno, node.end_lineno or node.lineno) for node in ast.walk(tree) if reports(node)]


def following(reached: set[tuple[str, int]], before):
    """A trace function that notes the lines of the checks as they run, and
    lets whoever traced before go on."""

    def called(frame, event, argument):
        others = [before(frame, event, argument) if before else None]
        file = frame.f_code.co_filename
        if os.path.dirname(file) != CHECKS_FOLDER:
            return others[0]

        def line(frame, event, argument):
            if event == "line":
                reached.add((file, frame.f_lineno))
            if others[0]:
                others[0] = others[0](frame, event, argument)
            return line

        return line

    return called


def every_reporting_line_is_reached(reached: set[tuple[str, int]]) -> None:
    missed = []
    for name in sorted(os.listdir(CHECKS_FOLDER)):
        path = os.path.join(CHECKS_FOLDER, name)
        if not name.endswith(".py") or path == __file__:
            continue
        for first, last in reporting_lines(path):
            if not any((path, line) in reached for line in range(first, last + 1)):
                missed.append(f"{name}:{first}")
    assert not missed, f"no case reaches these lines that report a problem: {', '.join(missed)}"


class Followed(unittest.TestSuite):
    """The cases, and after them the question of what they reached (rule 6)."""

    def run(self, result, debug=False):
        reached: set[tuple[str, int]] = set()
        before = sys.gettrace()
        sys.settrace(following(reached, before))
        try:
            super().run(result, debug)
        finally:
            sys.settrace(before)

        def every_reporting_line() -> None:
            every_reporting_line_is_reached(reached)

        unittest.FunctionTestCase(every_reporting_line).run(result)
        return result


def load_tests(loader: unittest.TestLoader, tests: unittest.TestSuite, pattern: str | None) -> Followed:
    return Followed([tests])


if __name__ == "__main__":
    unittest.main()
