"""The step of the examples that must not compile, tried (compile_fail.py).

Most cases write a small example, have the compiler of the project read it,
and give what the compiler says to the judgement of the step. The last ones
run the step itself, with cargo, on a workspace of one crate. No example
here depends on a crate, so the whole of it takes a few seconds, and no case
needs the guard for heavy runs.
"""

from __future__ import annotations

import contextlib
import io
import json
import subprocess
import tempfile
import unittest
from pathlib import Path

import compile_fail
from tooling import ROOT, build_environment

HEADER = "//! code: E0451\n//! message: of struct `Held` is private\n"
# A module with a private field, and `main` that the lines of a case fill.
EXAMPLE = HEADER + "mod vault {{\n    pub struct Held {{\n        key: u8,\n    }}\n}}\nfn main() {{\n{}}}\n"
REFUSED = "    let _ = vault::Held { key: 1 }; //~ error\n"


class Example(unittest.TestCase):
    def setUp(self) -> None:
        scratch = ROOT / "target" / "tmp"
        scratch.mkdir(parents=True, exist_ok=True)
        directory = tempfile.TemporaryDirectory(dir=scratch, prefix="compile-fail-")
        self.addCleanup(directory.cleanup)
        self.folder = Path(directory.name)

    def judged(self, text: str, others: dict[str, str] | None = None) -> tuple[list[str], int]:
        for name, content in {"example.rs": text, **(others or {})}.items():
            (self.folder / name).write_text(content, encoding="utf-8")
        command = ["rustc", "--edition", "2024", "--error-format=json", "--emit=metadata", "--out-dir", "out"]
        done = subprocess.run([*command, "example.rs"], cwd=self.folder, capture_output=True, text=True, check=False)
        messages = [json.loads(line) for line in done.stderr.split("\n") if line.startswith("{")]
        return compile_fail.judge("example.rs", text, messages, done.returncode == 0)

    def fails(self, result: tuple[list[str], int], *expected: str) -> None:
        found, _ = result
        self.assertEqual(len(found), len(expected), found)
        for line, text in zip(found, expected):
            self.assertIn(text, line)

    def test_an_example_that_is_refused_as_it_says_holds(self) -> None:
        # The compiler also writes its closing line, which counts the errors.
        self.assertEqual(self.judged(EXAMPLE.format(REFUSED)), ([], 1))

    def test_an_example_that_compiles_fails(self) -> None:
        self.fails(self.judged(EXAMPLE.format("")), "example.rs: compiles, and must not")

    def test_an_example_that_fails_with_another_code_fails(self) -> None:
        self.fails(
            self.judged(EXAMPLE.format("    let _ = vault::Gone; //~ error\n")),
            "refused with E0425, not E0451",
        )

    def test_an_error_without_a_code_fails(self) -> None:
        self.fails(self.judged(EXAMPLE.format("    let = ; //~ error\n")), "an error without a code, not E0451")

    def test_an_example_whose_message_does_not_hold_the_phrase_fails(self) -> None:
        text = EXAMPLE.format(REFUSED).replace("of struct `Held` is private", "of struct `Other` is private")
        self.fails(self.judged(text), "E0451 does not say `of struct `Other` is private`")

    def test_an_error_on_a_line_that_is_not_marked_fails(self) -> None:
        self.fails(
            self.judged(EXAMPLE.format(REFUSED.replace(" //~ error", ""))),
            "E0451 stands at example.rs:9, and not only on lines that end with `//~ error`",
        )

    def test_an_error_in_another_file_fails(self) -> None:
        # The error stands on line 4 of the other file; line 4 of the example
        # is marked.
        text = HEADER + "mod other;\nfn main() {} //~ error\n"
        other = (
            "mod vault { pub struct Held { key: u8 } }\n"
            "pub fn f() {\n"
            "    // the next line\n"
            "    let _ = vault::Held { key: 1 };\n"
            "}\n"
        )
        self.fails(self.judged(text, {"other.rs": other}), "E0451 stands at other.rs:4")

    def test_an_error_that_stands_nowhere_fails(self) -> None:
        error = {"level": "error", "code": {"code": "E0451"}, "message": "of struct `Held` is private", "spans": []}
        self.fails(compile_fail.judge("example.rs", EXAMPLE.format(REFUSED), [error], False), "stands at no place")

    def test_an_error_with_a_code_is_not_the_closing_line(self) -> None:
        error = {"level": "error", "code": {"code": "E0080"}, "message": "aborting due to this", "spans": []}
        self.fails(compile_fail.judge("example.rs", EXAMPLE.format(REFUSED), [error], False), "not E0451")

    def test_an_example_that_fails_twice_once_rightly_fails(self) -> None:
        two = REFUSED + "    let _ = vault::Held { key: 2 };\n"
        result = self.judged(EXAMPLE.format(two))
        self.fails(result, "E0451 stands at example.rs:10")
        self.assertEqual(result[1], 1)

    def test_a_run_that_failed_without_an_error_of_the_compiler_fails(self) -> None:
        self.fails(compile_fail.judge("example.rs", EXAMPLE.format(REFUSED), [], False), "was not checked")

    def test_an_example_that_does_not_say_what_it_expects_is_found(self) -> None:
        for text in (
            "fn main() {}\n",
            "//! code: E0451\nfn main() {}\n",
            "//! message: private\n//! code: E0451\n",
            "//! code: E451\n//! message: private\n",
            "//! code: E0451\n//! message: \n",
            "\n" + HEADER,
        ):
            with self.subTest(text=text):
                self.fails(compile_fail.judge("example.rs", text, [], False), "does not begin with `//! code: E")


class Listed(unittest.TestCase):
    """The examples of a small tree: each file with its line."""

    LINE = '[[example]]\nname = "{}"\nrequired-features = ["compile-fail"]\n'

    def listed(self, manifest: str, *files: str) -> tuple[list[str], list[str]]:
        scratch = ROOT / "target" / "tmp"
        scratch.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=scratch, prefix="compile-fail-") as directory:
            crate = Path(directory) / compile_fail.CRATE
            (crate / "examples").mkdir(parents=True)
            (crate / "Cargo.toml").write_text(manifest, encoding="utf-8")
            for name in files:
                (crate / "examples" / name).write_text("fn main() {}\n", encoding="utf-8")
            return compile_fail.listed(Path(directory))

    def test_a_file_and_its_line_go_together(self) -> None:
        self.assertEqual(self.listed(self.LINE.format("a"), "a.rs"), (["a"], []))

    def test_a_file_without_its_line_is_found(self) -> None:
        for manifest in (self.LINE.format("a"), self.LINE.format("a") + '[[example]]\nname = "b"\n'):
            with self.subTest(manifest=manifest):
                names, found = self.listed(manifest, "a.rs", "b.rs")
                self.assertEqual((names, len(found)), (["a"], 1), found)
                self.assertIn("examples/b.rs: no line of the manifest asks the feature `compile-fail`", found[0])

    def test_a_line_without_its_file_is_found(self) -> None:
        names, found = self.listed(self.LINE.format("a") + self.LINE.format("b"), "a.rs")
        self.assertEqual((names, len(found)), (["a"], 1), found)
        self.assertIn("the example b has no file", found[0])

    def test_no_example_at_all_is_found(self) -> None:
        names, found = self.listed("[package]\n")
        self.assertEqual((names, len(found)), ([], 1), found)
        self.assertIn("there is no example", found[0])


def unguarded(command: list[str], root: Path) -> subprocess.CompletedProcess[str]:
    """A build of one file is not heavy. What it says is not shown."""
    return subprocess.run(command, cwd=root, env=build_environment(), capture_output=True, text=True, check=False)


class Step(unittest.TestCase):
    """The step itself, with cargo, on a workspace whose one crate has the
    name and the place of the test kit and no dependency."""

    LOCK = 'version = 4\n\n[[package]]\nname = "teigdeig-testkit"\nversion = "{}"\n'
    MANIFEST = (
        '[package]\nname = "teigdeig-testkit"\nversion = "0.0.0"\nedition = "2024"\n\n'
        '[features]\ncompile-fail = []\n\n[[example]]\nname = "held"\nrequired-features = ["compile-fail"]\n'
    )

    def stepped(self, example: str, locked: str = "0.0.0") -> tuple[list[str], list[str]]:
        scratch = ROOT / "target" / "tmp"
        scratch.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=scratch, prefix="compile-fail-") as directory:
            files = {
                "Cargo.toml": '[workspace]\nmembers = ["crates/testkit"]\nresolver = "3"\n',
                "Cargo.lock": self.LOCK.format(locked),
                "crates/testkit/Cargo.toml": self.MANIFEST,
                "crates/testkit/src/lib.rs": "",
                "crates/testkit/examples/held.rs": example,
            }
            for name, content in files.items():
                path = Path(directory) / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(content, encoding="utf-8")
            with contextlib.redirect_stderr(io.StringIO()):
                return compile_fail.step(Path(directory), unguarded)

    def test_the_step_says_what_held(self) -> None:
        self.assertEqual(
            self.stepped(EXAMPLE.format(REFUSED)), ([], ["held: refused with E0451; errors on its marked lines: 1"])
        )

    def test_the_step_reports_an_example_that_compiles(self) -> None:
        self.assertEqual(
            self.stepped(EXAMPLE.format("")), (["crates/testkit/examples/held.rs: compiles, and must not"], [])
        )

    def test_the_step_does_not_change_the_lock_file(self) -> None:
        found, held = self.stepped(EXAMPLE.format(REFUSED), locked="9.9.9")
        self.assertEqual((len(found), held), (1, []), found)
        self.assertIn("was not checked", found[0])
