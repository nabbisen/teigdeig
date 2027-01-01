# Testing

The design pages make claims: *a member of one tenant cannot read
another's*, *a publication that stops anywhere changes nothing or
everything*. This page says how such claims are tested, at which level,
and what is not tested yet.

The rule of the project: **a property that matters has a test that fails
without it.** A test is named as the sentence that it proves —
`a_writer_that_was_delayed_cannot_move_a_site_back` — so the list of tests
reads as the list of what holds.

## The levels

| Level | Runs | Proves | Speed |
|---|---|---|---|
| **1. Unit tests** in each crate | Natively | The rules of the domain: parsing, validation, permissions, formats, the states of a publication, the public path | Milliseconds |
| **2. Tests across crates**, in `teigdeig-testkit` | Natively, on the real SQL engine and a bucket in memory | The use cases and the HTTP interface, with two tenants, with every role, and with failures injected | About a second |
| **3. The contracts of the ports**, in `teigdeig-port-contracts` | Natively on the stand-ins of level 2, and in the local runtime on the adapters to D1 and R2 | That what level 2 proves on stand-ins is true of the Workers: both keep the same promises | Milliseconds, and seconds |
| **4. End to end** | The two Workers as WebAssembly, in the local runtime | That the configuration and the runtime do what the other levels assume, and what everybody is told when the bucket is damaged | Seconds |
| **5. Static checks**, in the `policy` and `wasm` gates | On the sources, the configuration and the built modules | What no test of behaviour can show: that a dependency, a binding or a call is *absent* | Seconds |

Almost every decision is tested at levels 1 and 2, because everything that
decides anything is free of the platform
([0013](../adr/0013-crates-and-their-direction.md)). Level 3 is what makes
that worth something. Level 4 is kept for what only the runtime can show.

## The doubles are close to the real things

Tests at level 2 do not mock the stores. They use doubles that behave as
the real ones were observed to behave.

- **The SQL port is SQLite itself**, with the project's migrations. The
  statements that the tests run are the statements that production runs,
  text for text. The registry and the tenant data are two separate
  databases in the tests too. An integer of more than 53 bits is refused,
  as the adapter to D1 refuses it.
- **The bucket** is a map in memory that keeps the two conditional writes —
  *only if absent*, *only this version* — verifies the checksum of what is
  written, records it, and reads no object that is larger than the port
  reads.
- **The clock and the identifiers repeat.** A test world starts at the same
  time and makes the same identifiers, so a whole journey can be compared
  byte for byte with the same journey in another world.

### Failures on demand

Every call to a store passes a switch that can make it fail in two ways:

- **before**: the call fails and nothing happened;
- **after**: the call took effect, and its answer is lost.

The second is the one that naive code does not survive. The switch can be
set for the *n*-th call of a request, which makes it possible to test a
request against **every** place where it can stop: record the calls of a
clean run, then run the request once for each call and each way, each time
in a new and identical world. The publication tests do this for a first
publication, a later one and a reactivation
([publication](publication.md#what-tests-prove-it)); the tests of
provisioning do it for a new tenant and for a hostname.

Both doubles can also hold a caller at a chosen call and run something else
in the meantime, which is how races are tested without threads and without
luck: two requests for one slug, two authors on one revision, the same
publication requested twice at once.

## The contracts of the ports

Everything at level 2 is proved on stand-ins. It is true of the Workers
only as far as the adapters to D1 and R2 behave as the stand-ins do, and
the adapters cannot run outside the runtime. "The stand-ins were written
with care" is not evidence.

So what a port promises is written once, as code: the crate
`teigdeig-port-contracts` asks whatever stands behind a port for each
promise and records what it found. It is run twice.

| Asked of | By | In the gate |
|---|---|---|
| The stand-ins: SQLite in memory, the bucket in memory | A test of `teigdeig-testkit` | `test` |
| The adapters to D1 and R2 (`teigdeig-worker-adapters`) | The probe Worker, in the local runtime | `e2e` |

Nothing of either may fail. What is asked:

- **SQL.** A value comes back as it went in, by the name of its column and
  in the order of its statement, or is refused: an integer of more than 53
  bits, a number that is no integer, a value that is neither text nor
  number. Every statement says how many rows it changed, alone and inside a
  batch, also when it follows one that changed something and changes
  nothing itself — by a condition that finds no row, a key that is taken,
  a selection that is empty, or a condition that holds back the update
  which an insert became. A batch that is refused leaves nothing
  behind, whether a constraint ended it or a statement that cannot run. A
  constraint that refused — a key, a missing value, a check, a foreign key,
  the kind of a column — is told apart from a statement that cannot run.
- **The bucket.** Each of the two conditional writes in both of its halves:
  the write that happens, and the write that is refused, after which the
  object is read again to see that nothing of it changed. Bytes that do not
  match their digest are not written. An object that was written without a
  digest has none. An object that is too large to read is refused and not
  cut.

**The probe** (`workers/probe`) is a Worker of its own and no part of the
product. It has a database and a bucket of its own, uses the adapters that
the studio uses and no others, and answers one address with its report. It
is never deployed: the configuration that is committed does not tell it
that the environment is one for development, and without that it answers
nothing. The `policy` gate checks that its stores are none of the
product's and that it runs under the same compatibility date.

The probe also asks for what only the runtime has: that the clock tells a
time, that the random generator gives other numbers each time, and what
the adapter makes of the errors that D1 is documented to give when it
cannot be reached.

The catalogue of statements is held to the contract from its side as well:
no statement both writes and reads rows, which is the one thing that the
two adapters would answer differently, and none has more values or more
text than D1 is documented to take.

What the probe shows is how the *local runtime* behaves. See
[validation](validation.md) for what that is worth.

## What the tests across crates hold

| Module | Proves |
|---|---|
| `borrowed_ports` | Ports of somebody's own making, whose registry says "owner" to everybody, give sessions with which every use case reaches those ports' stores and asks the other stores nothing |
| `authorization` | Every role can do exactly what the table of permissions says; the permissions that a member is shown are the ones that work; a suspended tenant can be read and not changed; a tenant keeps one owner |
| `isolation` | With two tenants on every path: one statement decides about a session; no identifier of the other finds anything; no row can refer to a row of the other; the work of one changes nothing of the other; a hostname serves its own site; every statement on tenant data sees one tenant, whatever else is stored |
| `catalogue` | Every statement is accepted by its own database and refused by the other, and is one that the platform is documented to take; one journey runs every statement |
| `authoring` | A save answers with the revision that it wrote; two authors who start from the same revision cannot both save; lists come newest first and say when they were cut |
| `provisioning` | A slug that is taken costs nothing and names its tenant; two requests for one slug make one tenant; a tenant or a binding that stops anywhere is there completely or not at all |
| `publication` | The properties of [publication](publication.md), including stopping anywhere, delayed writers, damaged releases, the bounds of the work, and requests that meet each other |
| `interface` | The HTTP interface: the order of the checks, every address with every method and every role, every refusal and its shape, that a stranger learns nothing, that a list never passes for more than it is |
| `contracts` | The doubles keep what the ports promise; doubles that were broken on purpose are found |
| `bucket` | The double's own conditions, its failures on demand and its hooks |
| `schemas` | Every version of a schema is as the file that keeps it says (`schemas/`), and every file has its version |

Some tests are of another kind: they are code that **must not compile**.
A statement cannot be made from text; a store, which comes out of the
ports sealed, can neither be reached outside the use cases nor handed out
by ports that did not seal it, for each of the three stores, and neither
can who the operator is; and neither a tenant's session nor the operator's
can be made from its parts.

Each is a file of `crates/testkit/examples/` that names the code of the
error which must refuse it and a phrase of its message, and marks the
lines where that error may stand. Its line in the manifest asks for the
feature `compile-fail`, which nothing switches on, so no build, lint or
test compiles it. A step of the `test` gate (`tools/compile_fail.py`) has
the compiler check each one with the feature, and fails unless it is
refused, and every error has that code and that phrase and stands on a
marked line.

## End to end

`python3 tools/gate.py e2e` builds both Workers and the probe, starts them
in the local runtime with real local D1 databases and a real local R2
bucket, and does three things.

1. **It reads the report of the probe.** Every promise of the ports must
   hold; each one that does not is printed.
2. **It walks one journey.** An operator creates two tenants and binds
   their hostnames; members write, mark and publish; the public reads; a
   release is taken back. Along the way it checks what only this level can:
   the exact bytes and headers of public answers, that the hostname of a
   request is the runtime's and not a header's, that unknown methods are
   refused, that a query string changes nothing, that the studio is not
   reachable on a public hostname, and that one tenant's journey leaves the
   other untouched.
3. **It damages the bucket.** Nothing of teigdeig can remove a published
   object or change its bytes, so the tool that runs the local runtime
   lets the test do it. An object without its digest, with other bytes, or
   gone: the public is told that the site is unavailable and when to come
   again, and gets nothing of the object. A publication whose document is
   such an object fails, moves nothing, and says what it found; when the
   object is put back, a new request is published.

The local runtime is the platform's own, in the pinned version. It is not
the platform. What it showed, and what still has to be confirmed on a real
account, is on the [validation](validation.md) page.

## Static checks

Some properties are about what is *not* there, and are checked on the
artefacts. The `policy` gate has one module for each rule
(`tools/checks/`):

| Check | The rule |
|---|---|
| `layers` | Every crate depends on exactly the crates of its list; the public Worker reaches neither the studio's code nor an adapter that can write; nothing of the product depends on what exists for tests |
| `proofs` | The module that makes sessions has the digest that the check holds; the proofs of access to a tenant and of the operator are each made in that module; what opens the operator's session and finds a principal is named in the sign-in, and what opens a tenant's session and lists a principal's tenants once in the handlers; SQL is run as text only below the catalogue, by the adapter and the probe; a store or the ports are implemented only in the files that are listed; the workspace forbids `unsafe`, and every crate takes its lints |
| `bindings` | The public Worker has one binding; a Worker names a binding only where and as often as is listed, and writes no name that opens a database, or that is a method of one — names read from one version of the runtime, so another version fails until they were read again; each Worker has one configuration file, which declares no variable and no real database; the probe has stores of its own |
| `placement` | Tests live beside the code that they test, in `tests.rs`, and are compiled for tests only, and in a file of product code the word `test` stands over the declaration of a module and nowhere else, so that the product cannot ask whether it is under test; code of the product is the same in every build, so there too a word that begins with `cfg` stands in that one place and none begins with `debug_assert`, and no crate but the test kit declares a feature, nor is a crate of the workspace given one; a macro is defined only in the files that are listed; there is no `mod.rs`; code comes into a build only as a module that lies where its name says: no `path`, no `include!`, no build script |
| `versions` | The tools and the local runtime are pinned to one exact version each |
| `workflows` | Actions are named by commit; the token of a run may only read |
| `release` | The version, the changelog and the versions of the interfaces agree with what the owner decided; a migration or a version of a schema that was released has not changed, and a release lists each |
| `book`, `rfcs` | Every page is in the table of contents; decision records and RFCs are numbered, indexed, and in the state that their place says |
| `content` | Nothing is committed that names a machine, a person's address or a secret, or that is not text |

The `wasm` gate looks into the built modules: each stays within its size
and names no folder of the machine that built it, and the public Worker
contains none of the text that only the studio has — SQL, the header of
the sign-in, the names of its variables.

The checks that read Rust read every `.rs` file of the tree, wherever it
lies. They read words, not lines and not grammar, without comments and
without what a string holds. They expand no macro: what a macro puts
together out of pieces can pass them. So a macro is defined in few files,
which are listed, and what one of those puts together, or a macro of a
dependency, is seen by review only.

Where a rule can be a type instead, it is one, and the check is only the
net behind it: a statement is a value that only the catalogue makes; a
store comes out of the ports sealed, and only the use cases open a seal; a
session is made in one module and carries the ports that it was opened on.

## Checking the tests

A test that cannot fail proves nothing. Four of the test suites are
therefore tested themselves, permanently, each time the gates run:

- **The policy checks.** For every check there is a small tree that keeps
  its rule, and defects that are planted into it. Each defect must be
  reported, and nothing else with it. Each alternative of a pattern that
  forbids is written with a sample, which is reported, and is no longer
  reported when the alternative is left out. And the self-test follows
  its own run: it fails when no case reached a line that reports a
  problem (`tools/checks/selftest.py`).
- **The comparison of two tenants.** The test that every statement on
  tenant data sees one tenant runs a second time against statements that
  were broken on purpose — a comparison turned around, a tenant left out of
  a condition or of a join — and must find each of them.
- **The contracts of the ports.** They are asked of doubles that break one
  promise each — a batch that is not atomic, a count that is stale, a
  constraint taken for something else, a write that ignores its condition
  or trusts a digest — and must find each by name.
- **The step of the examples that must not compile.** It is first given
  small examples of its own, which the compiler reads: one that compiles,
  one refused with another code, one refused on a line that is not marked,
  one that fails twice, once rightly. It must report each
  (`tools/compile_fail_cases.py`).

Beyond that, defects were planted by hand during the kickoff, one at a
time, to see whether the tests notice. Each copy was restored afterwards.

| Planted defect | Result |
|---|---|
| Activation without the check that the publication is still `activating` | Found |
| That check made *before* the pointer is read, instead of after | Found |
| Verification that skips the documents | Found |
| A failure that is recorded whatever state the publication has reached | Found |
| A save that answers with the newest revision instead of the one it wrote | Found |
| No check of the permission before the request is read | Found |
| A list that always says it is complete | Found |
| A publication that freezes any number of entries | Found |
| A hostname that is accepted in any spelling | Found |
| A statement that reads the entries of every tenant from one tenant on | **Not found at first** |
| A statement that advances the revision of any tenant's entry | **Not found at first** |

The last two are why the comparison of two tenants is now built as it is.
The first version compared a tenant alone with the same tenant beside one
neighbour, and the neighbour happened to sort before the tenant and to be
at rest. The test now uses three neighbours — one that sorts last and
keeps step with the tenant, one that has finished, one that is in the
middle of the same work — and is itself tested against broken statements,
as said above. A defect that a test missed was a defect of the test, and
was mended there.

Doing this systematically, with a tool, is listed below.

## Where tests live, and how to run them

- A module `foo.rs` has its tests in `foo/tests.rs`. The `policy` gate
  refuses a test anywhere else.
- Tests that need more than one crate live in `teigdeig-testkit`, which no
  product code depends on.

```sh
python3 tools/gate.py test        # levels 1 and 2, and level 3 on the doubles
python3 tools/gate.py e2e         # level 3 on the adapters, and level 4
python3 tools/gate.py policy wasm # level 5
python3 tools/gate.py             # everything
```

[Development](../project/development.md) describes the gates.

## Not tested yet

| What | Why not, and when |
|---|---|
| **The real platform** | Needs an account that is not production; scheduled as its own milestone. The probe is made to run there as it runs here |
| **Two requests at the very same moment** | Races are tested by holding one caller at a chosen call, which shows every order of two requests and not what a store does with two writes that truly overlap. That is the platform's promise, and part of the same milestone |
| **Load and limits** | The same; nothing is known about time or cost under load |
| **Accessibility and the interface for people** | There are no pages yet; the tests begin with the first page |
| **Generated inputs** | Parsers and validation are tested with chosen cases. Property-based tests and fuzzing are planned for the parsers of hostnames, identifiers, paths and the formats of the bucket |
| **Mutation testing as a routine** | Done by hand, as the table above says; a tool would make it part of a release |
| **Migrations of data** | There is one version of each schema; the first change brings the first test |
