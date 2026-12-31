# 0015 — Eight gates, one command; tools in Python without dependencies

**Status.** Accepted

## Context

A rule that nothing checks is kept until the first busy day. The project
has rules that matter: the direction of dependencies, the absence of
`unsafe` and of panics, what the public Worker may be bound to, which
licences are acceptable, that the documentation builds and its links hold.

The checks must be the same for a person at a desk, for an agent of the
development team and for continuous integration, or "it passed for me"
returns. They must also be considerate: builds on a shared machine heat it
and take its cores.

## Decision

1. **There are eight gates**, and each has one name:

   | Gate | What it checks |
   |---|---|
   | `policy` | The project's own rules: the dependency graph, where proofs of access are made and where SQL is run as text, the Workers' bindings, where tests live, versions that must agree, the version of the workspace and the changelog, the workflows of continuous integration, the shape of the book, the RFC folders, what must not be committed |
   | `fmt` | Formatting of the Rust code |
   | `lint` | Clippy with the workspace's lints, warnings as errors, for the native target and for WebAssembly |
   | `test` | The tests of the workspace; and each example that must not compile is refused by the compiler, with the error that it names and no other |
   | `docs` | The book builds and its links resolve, to pages and to headings; the API documentation builds without a warning, for the crates and for the Workers |
   | `deny` | Licences, advisories, sources and duplicates of every dependency |
   | `wasm` | Both Workers build for release, their size is within its budget, no module names a folder of the machine that built it, and the public one contains nothing of the studio |
   | `e2e` | The system runs in the local runtime: the adapters keep what their ports promise, the end-to-end journey passes, and a damaged bucket is answered as designed |

2. **One command runs them**: `python3 tools/gate.py` runs all of them,
   and `python3 tools/gate.py NAME…` runs the named ones.
   Continuous integration runs the same command.
3. **The tools are written in Python and use its standard library
   only.** Nothing is installed to run a gate except the tools that the
   gate itself checks with.
4. **Every version of a tool is written once**: the toolchain in
   `rust-toolchain.toml`, the tools that Cargo installs in
   `tools/versions.toml`, the local runtime in `package.json`. The tools
   are installed into the working copy by `tools/dev.py setup` and not
   into the machine.
5. **Every heavy command goes through `tools/heavy.py`**, which runs one
   at a time, at the lowest priority, on at most half of the cores, and
   pauses while the processor is hot. On a runner of continuous
   integration the guard steps aside.
6. **A gate that cannot run fails.** A missing tool is a failure with the
   command that installs it, never a silent pass.
7. **Before a push, a contributor runs the gates that the change
   touches.** Continuous integration runs all of them on every push to
   the trunk, and whoever pushed watches it to the end.
8. **A check is tested like the code that it checks.** Each rule of the
   `policy` gate has a small tree that keeps it and a planted defect for
   every part of it; the gate first runs its checks on those, and fails
   when a defect is not reported. The step of the `test` gate that has
   the compiler refuse the examples is tried on examples of its own in
   the same way, every time it runs. A check that cannot fail is worse
   than none, because it is believed.

## Alternatives

- **A Makefile or a task runner.** One more tool to install, and logic
  in a language that is poor at it.
- **Shell scripts.** They differ between shells and systems, and the
  checks of the `policy` gate need real parsing.
- **Rust for the tools** (an `xtask` crate). The same language as the
  product. But every run of a gate would start with a build, and the
  guard has to exist before any build may run.

## Consequences

- The gates read the same in every environment, and a new rule has an
  obvious place.
- A new rule costs more than its check: it needs its planted defects too.
- Python 3.11 or later is required, for its TOML parser.
- Left to itself, `worker-build` downloads two programs when it builds a
  Worker, `wasm-bindgen` and the optimizer `wasm-opt`, and runs them
  without checking what it received. The build of this project therefore
  downloads nothing: it runs a `wasm-bindgen` that `tools/dev.py setup`
  built from source in the pinned version, and it leaves the optimizer
  out. That costs less than two percent of the compressed size of a
  Worker; the measurement is on [the validation
  page](../design/validation.md).

## Revisit when

The gates take so long that people stop running them. Then the slow ones
are split or cached; they are not dropped.
