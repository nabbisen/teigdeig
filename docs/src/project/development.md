# Development

Everything that somebody who changes teigdeig needs to know about the
working copy: how to set it up, where things are, which rules the code
keeps, and how a change is checked.

## Setting up

You need:

| Tool | Version | For |
|---|---|---|
| Rust, through `rustup` | The one in `rust-toolchain.toml`, which `rustup` installs by itself | Everything |
| Node.js | 22.19 or newer | The local runtime |
| Python | 3.11 or newer | The project's tools, which use the standard library only |
| Git | Any recent | The policy checks ask it which files are tracked |

Then, once:

```sh
python3 tools/dev.py setup
```

This installs the pinned tools **into the working copy** — `.tools/` and
`node_modules/` — and nowhere else. The tools of the Rust world are built
from source in the versions that `tools/versions.toml` names, so the first
run takes several minutes. A tool that is already on your `PATH` in exactly
the pinned version is used instead of being built again.

Nothing in this repository needs an account at Cloudflare, and nothing
deploys.

## Running it

```sh
python3 tools/dev.py demo     # both Workers, with a tenant and a published entry
python3 tools/dev.py serve    # both Workers, with empty stores
```

Both listen on this machine only, and keep their stores in memory. [The
quick start](../guide/quick-start.md) walks through the demo.

## The gates

A gate is a check that a change must pass before it is pushed. There are
eight, and one command runs them:

```sh
python3 tools/gate.py              # every gate
python3 tools/gate.py fmt test     # the gates that are named
python3 tools/gate.py --list
```

| Gate | Holds when |
|---|---|
| `policy` | The rules of the project that no compiler checks are kept (below) |
| `fmt` | The code is formatted |
| `lint` | Clippy reports nothing, natively and for WebAssembly; the tools parse |
| `test` | Every test passes, and each example that must not compile is refused by the error that it names |
| `docs` | This book builds and its links lead somewhere; the API documentation builds without a warning, for the crates and for the Workers |
| `deny` | No dependency has a known vulnerability, an unaccepted licence or an unknown source |
| `wasm` | Both Workers build, stay within their sizes and name nothing of the machine that built them, and the public one contains nothing of the studio |
| `e2e` | In the local runtime, the adapters keep what their ports promise, both Workers do the whole way, and a damaged bucket is answered as designed |

Every gate runs even when an earlier one fails, so one run shows
everything there is to fix. Continuous integration runs the same command.

**Before pushing, run the gates that your change touches.** Continuous
integration is the full run; it is not a substitute for looking first.

### What `policy` checks

| Check | Rule |
|---|---|
| `layers` | Each crate depends on exactly the crates that [0013](../adr/0013-crates-and-their-direction.md) allows; the public Worker reaches nothing of the studio; nothing of the product depends on what exists for tests |
| `proofs` | The module that makes sessions has the digest that the check holds; the proof of access to a tenant and the proof of the operator are each made there; what says whom a request acts for is named in the sign-in and the handlers only; SQL is run as text only by the adapter and the probe; `Ports`, the SQL port and the bucket port are implemented in the files that are listed, and come in under no other name; the workspace forbids `unsafe`, and every crate takes its lints |
| `bindings` | The public Worker has the bucket and nothing else; the studio has its two databases and the bucket; the committed configuration declares no variable; the probe has stores of its own; each Worker has one configuration file; its sources name a binding where and as often as is listed, and write no name that opens a database, or of a method of one; the build uses the version of the runtime that those names were read from |
| `placement` | No `mod.rs`; tests in `tests.rs` beside their module; every `mod tests` is under `#[cfg(test)]`, in a file of product code the word `test` stands over the declaration of a module and nowhere else, whatever it would be used for; the product is the same in every build, so there a word that begins with `cfg` stands in that one place and none begins with `debug_assert`, and no crate but the test kit has `[features]`, nor is a crate of the workspace given `features`; a macro is defined only in the files that are listed; no `path` attribute, no `path` of a target, no `include!`, no build script and no linked folder; `include_str!` and `include_bytes!` only in the files that are listed |
| `versions` | The pinned tools are the versions that the lock files name |
| `release` | The version of the workspace is three numbers of the major version that the owner decided — 0 — with `-dev` between releases, and agrees with the changelog, whose releases stand newest first with their days; a release commit has nothing unreleased and lists its migrations and its files of schemas; a migration that was released is as it was released, and so is the file that keeps a released version of a schema, whose version is still in the code; the code names each interface that others build on in its promised version. Two constants of this check are the owner's |
| `workflows` | A workflow of continuous integration names each action by its commit, and its token may only read |
| `book` | Every page is in the table of contents; decision records are named, numbered and listed |
| `rfcs` | RFCs are in the folder of their status, numbered once, and listed |
| `content` | Nothing private is committed: no path of a home directory, no key, no token, no address of a real machine |

The checks are tested themselves. Before they look at the repository, the
gate runs each of them on small trees with one planted defect each
(`tools/checks/selftest.py`), and fails when a defect is not found, when
an alternative of a forbidding pattern can be left out unnoticed, and when
a line that reports a problem is reached by no case. **A new rule comes
with its planted defects.**

### Heavy runs

Commands that build or test run behind `tools/heavy.py`. On a desk that is
shared with other work it runs one heavy command at a time, at the lowest
priority, on at most half of the cores, and pauses it while the processor
is hot. It prints the duration and the peak temperature at the end. In
continuous integration it steps aside.

`TEIGDEIG_HEAVY_JOBS` lowers the number of cores further.

## The repository

```text
crates/
  core/            the domain: no input, no output, no clock
  delivery/        the public path, as a pure function
  app/             ports, the catalogue of SQL, the use cases
  api/             the studio's HTTP interface
  port-contracts/  for tests: what the ports promise, as checks
  testkit/         for tests: the doubles of the ports, the tests across crates
workers/
  adapters/        the ports on the runtime: D1, R2, clock, random generator
  delivery/        the public Worker: an entry point
  studio/          the studio Worker: an entry point
  probe/           for tests: asks the adapters for the promises of their ports
migrations/
  registry/    the schema of the registry
  tenant-data/ the schema of tenant data
schemas/       the released versions of the content schemas, one file each
tools/         the gates, the developer's commands, the local runtime
docs/          this book
rfcs/          the RFCs and their handoffs
```

[Architecture](../design/architecture.md) says what each crate is for.

## Rules that the code keeps

Most are enforced by a lint or a gate. They are listed so that nobody
meets them first as an error.

**Rust**

- Edition 2024. The toolchain is pinned; no other is tested.
- **No `unsafe`.** It is forbidden for the workspace.
- **Product code does not panic.** `unwrap`, `expect`, `panic!`,
  `unreachable!`, `todo!`, indexing and slicing are errors outside tests.
  A case that "cannot happen" is an error value that says what happened.
- **No lint is switched off** in product code.
- A module is `foo.rs`; its tests are `foo/tests.rs`. There is no `mod.rs`.
- Async traits are written as methods that return `impl Future`. The
  platform has no threads, so nothing needs to be `Send`.

**The domain**

- A value that has rules gets a type that can only be made by checking the
  rules: `Hostname`, `Slug`, `TenantId`, `Fields`, `DocumentPath`. Code
  that holds one does not check again.
- A parser accepts one spelling. It refuses what it does not know and
  repairs nothing.
- `teigdeig-core` reads no clock and makes no random number. Time and
  randomness come in as arguments, so everything can be repeated.

**SQL**

- Every statement is in the catalogue, `crates/app/src/statements.rs`. No
  statement is built from input.
- A statement belongs to one database. A statement on tenant data binds
  the tenant as `?1` for every table that it touches.
- A rule that a caller can run into is a condition inside the statement,
  answered by the number of rows that changed.
- A change of more than one row is one statement or one batch.

- A statement that returns rows returns a bounded number of them.
- A statement is a value that only the catalogue makes. Nothing else can
  hand SQL to a database, and the compiler says so.

**The bucket**

- Objects are written *only if absent*. The one exception is the pointer
  of a site, which is replaced *only in the version that was read*.

**The ports**

- A use case reaches a store through a port, and only a use case can: the
  ports hand a store out sealed, only the crate of the use cases opens a
  seal, and no ports can hand out the seal of others.
- What a port promises is a check in `teigdeig-port-contracts`. Both of
  its implementations are asked for it: the double by the `test` gate, the
  adapter by the probe in the `e2e` gate.
- An adapter decides nothing, and has no path that stops the Worker.

**The interface**

- A refusal is a problem document with a stable name. A new kind of
  refusal gets a new name; an existing name keeps its meaning.
- "Not yours" and "does not exist" are one answer.
- Nobody is told anything about a request before it is known that they
  may make it: the permission comes before the query, the headers and the
  body.
- 400 is for a request that cannot be read; 422 for one that was read and
  asks for something that cannot be; 409 for one that cannot be done now.
- A list says whether it is complete.

## Doing common things

**A new statement.** Add it to the catalogue with its database; add the
method that runs it to the handle of that database; run the `test` gate —
the catalogue tests check its shape, one journey must run it, and a
statement on tenant data must answer the same whatever other tenants have
stored.

**A new promise of a port.** Write it as a check in
`teigdeig-port-contracts`, and add a double that breaks it to the tests of
the contracts in the test kit, which must find it. The `e2e` gate then
asks the adapter.

**A new operation of the studio.** Add the use case to `teigdeig-app`,
taking a session and asking for its permission first. Add the route and
its methods, the handler and the view to `teigdeig-api`. Add the operation
to the matrix of roles in the test kit. Describe it in [the
reference](../reference/development-api.md).

**A new permission.** Add it to the core and to the roles that have it.
The matrix test fails until every operation has been looked at again.

**A new dependency.** Ask first whether the code is small enough to write.
Then add it to the workspace, with an exact reason in the change; the
`policy` gate needs the crate's list updated, and the `deny` gate must
accept its licence.

**A new page of this book.** Add the file and its line in
`docs/src/SUMMARY.md`. The `policy` and `docs` gates refuse a page that is
not listed and a link that leads nowhere.

## Versions of tools

Every tool has one pinned version, in one of three places:

| Where | What |
|---|---|
| `rust-toolchain.toml` | The compiler, Clippy, rustfmt, the WebAssembly target |
| `tools/versions.toml` | Tools that are installed with `cargo install` |
| `package.json` and its lock file | The local runtime |

A change of a version is a change like any other: it passes the gates and
says why.
