# RFC 001 — Foundation and walking skeleton

**Status.** Implemented (0.1.0)
**Tracks.** Milestone 0.1.0. The requirements with the state *Built* on
the requirement pages of the book (`docs/src/requirements/`).
**Touches.** Everything: the repository starts here.

## Summary

teigdeig begins with one thin path through its whole architecture, real at
each step: an operator creates a tenant and binds a hostname; a member
writes an entry and publishes; the public reads it at the tenant's
hostname; a release is taken back. Around that path stand the things that
all later work builds on: the boundaries between tenants and between
private and public, the tests that prove them, the tools, the gates and
the documentation.

This RFC was written together with the work that it describes. That is an
exception to "design before implementation", made once and recorded in
decision record 0002: at the start there is nothing for a design to point
at. The RFC is the record of what the foundation is and of how it is known
to hold.

## Why

The documents that the project started from describe a product and ask for
a phase of discovery. The brief of the kickoff asked for a real project
and a first implementation. Four risks decide whether the architecture is
sound, and none of them can be retired on paper:

1. **Isolation.** Can the boundary between tenants be built so that
   crossing it is hard to write, and can that be tested?
2. **Publication.** Can a change become public all at once or not at all,
   across a database and an object store that share no transaction?
3. **Delivery.** Can the public side be kept unable to reach anything
   unpublished, and still decide by hostname whose content it serves?
4. **The platform.** Does Rust on Cloudflare Workers carry this, with a
   domain that is tested without the platform?

A walking skeleton answers each with running code, and gives the
development team an example instead of a description.

## Scope

**In it.**

- The workspace, with one direction of dependency: four crates of the
  product, the adapters to the platform, and two Workers. Beside them,
  for tests only: the contracts of the ports, the test kit, and a probe
  that asks the adapters for those contracts.
- The registry and the data of tenants as two databases, with their first
  migrations.
- Principals, tenants, sites, memberships with four provisional roles,
  hostnames.
- Entries of two starter kinds, with immutable revisions and strict
  validation.
- Publication as a stored state machine, with immutable releases and one
  pointer for each site.
- The public path: from a hostname and a path to a verified document.
- An interface for programs to the studio, and a sign-in for development.
- A local runtime for both Workers, an end-to-end journey, eight gates,
  and checks of the project's own rules that are tested on planted
  defects.
- The book: requirements, design, decisions, open decisions, reference.

**Not in it**, on purpose: real sign-in and sessions; pages for people;
media; kinds of content of a tenant's own; rendering of pages; a cache;
limits and quotas; an audit log; removal of anything; backups and export;
deployment. Each is placed in `ROADMAP.md`.

## Design

The design is in the book, and is not repeated here.

| Part | Page | Decision records |
|---|---|---|
| The shape of the system | `docs/src/design/architecture.md` | 0003, 0005, 0013 |
| Tenants, access, hostnames | `docs/src/design/tenancy.md` | 0008, 0009, 0010, 0011, 0012 |
| Content | `docs/src/design/content.md` | 0004 |
| Publication | `docs/src/design/publication.md` | 0006 |
| Delivery | `docs/src/design/delivery.md` | 0007, 0016 |
| Security and the threat model | `docs/src/design/security.md` | 0014 |
| Testing, and what was tried | `docs/src/design/testing.md`, `docs/src/design/validation.md` | 0015 |
| What the public gets | `docs/src/reference/public-contract.md` | 0016 |
| The studio's interface for development | `docs/src/reference/development-api.md` | 0014 |
| The layout of the bucket | `docs/src/reference/published-layout.md` | 0006 |

### Security

Everything is new, so the whole threat model is new: it is the page
*Security and the threat model*. The foundation has no real sign-in, and
says so wherever a reader might assume otherwise; the committed
configuration makes a deployed Worker refuse every request.

## Alternatives

- **A phase of discovery and a proof of concept first**, as the starting
  documents propose. The questions that it would answer on the platform
  are kept, as the milestone *Evidence on the real platform*; the questions about the market are the
  owner's. See `docs/src/project/departures.md`.
- **An existing content management system as the core.** Decision record
  0004.
- **One Worker and one database**, split later. The split is cheapest
  before anything depends on its absence. Decision records 0005 and 0009.

## Acceptance criteria

These are the exit criteria of milestone 0.1.0.

1. The whole path works in the local runtime, end to end, as a gate.
2. Isolation between tenants is tested with two tenants on every path that
   exists.
3. A publication that stops at any call changes nothing or everything, and
   repeating it finishes it exactly once.
4. The public Worker cannot reach unpublished data, and a gate checks its
   configuration, its dependencies and its built module.
5. All eight gates pass, on a developer's machine and in continuous
   integration.
6. The requirements, the design, the decisions and what is undecided are
   written, and the book builds with its links checked.
7. The foundation was reviewed for security, the findings are recorded,
   and the threat model is written.
8. The owner has reviewed the foundation and approved the release.

## Units

The foundation was built as one piece by the architect. It has one unit
for the development team, which is a reading and not a change:

| Unit | Delivers | Depends on |
|---|---|---|
| 001-01 | [A reading of the foundation by those who will build on it](../handoffs/001-foundation-and-walking-skeleton/01-reading-the-foundation.md): what does not hold, what is unclear, what is missing | — |

## Risks and open questions

- **The platform was not tried.** Everything was run in the local runtime.
  What was observed there and what still has to be confirmed on a real
  account is listed in `docs/src/design/validation.md`. The milestone
  *Evidence on the real platform*
  exists for this. In particular, what the native tests prove is proved
  on stand-ins for the stores; the adapters keep the same contracts in
  the local runtime, and that has to be shown again on the platform.
- **The architect reviewed the architect's own code.** Automated readers
  reviewed it independently (see *Evidence*), but nobody who has to build
  on it has read it yet. Unit 001-01 exists for this.
- **The cost of the public path** is known as arithmetic only, and the
  arithmetic says that reads of the object store dominate it. A cache is a
  design of its own.
- **Sixteen decisions are open**, `docs/src/requirements/open-decisions.md`.
  None blocks this milestone.

## Evidence

What was run, on the candidate as it was on `main` before the release. Every figure is printed
again by the command that is named with it.

### By criterion

| | Criterion | Evidence |
|---|---|---|
| 1 | The whole path works in the local runtime, as a gate | `python3 tools/gate.py e2e`: 178 checks hold. Both Workers run as WebAssembly in the platform's local runtime, with local D1 databases and a local R2 bucket. The journey has two tenants, and ends with the bucket damaged on purpose and mended |
| 2 | Isolation is tested with two tenants on every path | The modules `isolation`, `authorization` and `interface` of the test kit: every address with every method and every role, from inside and from outside each tenant; no identifier of another tenant finds anything; every statement that a tenant's journey runs answers the same among three other tenants as alone. The comparison is itself run against statements that were broken on purpose |
| 3 | A publication that stops at any call changes nothing or everything | The module `publication`: for a first publication, a later one and a reactivation, the request is stopped at every call to a store, before and after the call took effect; each time the public sees the old state or the new one, and the repeated request publishes exactly once. Delayed writers, two writers, and damaged releases have their own tests |
| 4 | The public Worker cannot reach unpublished data | `python3 tools/gate.py policy wasm`: the Worker has one binding, the bucket; its crate reaches none of the studio's crates and no adapter that can write; its built module contains none of the texts that only the studio has |
| 5 | All eight gates pass | On the architect's machine: every gate holds. 236 tests and three examples that must not compile; the checks of the `policy` gate were tried on 113 cases of their own. In continuous integration: the same, see *Continuous integration* below |
| 6 | The documentation is written, and the book builds | `python3 tools/gate.py docs`: the book builds, every link leads to a page and to a heading, and the API documentation builds without a warning. The requirements have a state each; sixteen decisions are listed as open |
| 7 | The foundation was reviewed for security | Below. The threat model is `docs/src/design/security.md` |
| 8 | The owner has reviewed and approved | The owner reviewed the readiness report and approved the release on 2026-12-31, as "the foundation, not for deployment", together with the list of licences that dependencies may have (D-11) |

### The review

The foundation was read by two reviewers that had not written it:
automated readers, one for the isolation of tenants, authorization and the
interface, one for publication, delivery and the adapters to the platform.
Each had the design's claims for its area and the task to break them.
Their findings were checked against the code before anything was changed,
and each change has a test that fails without it. The architect then went
over the tools and the tests with the same question. The principal
findings:

| Found | Done |
|---|---|
| A publication could be recorded as failed after the pointer of its site was replaced | A publication fails before activation only. The statement that records a failure names the states in which it may, and the step of activation has no way to answer with one |
| The work of one publication grew with what a tenant had stored, and a release was built several times in a request | The inputs are measured before they are read: at most 201 documents and 8 MiB. A release is built once, and the bucket is asked twice for each document. A test counts |
| A session was decided by two statements, between which a membership could change | One statement decides, and it is the same for a tenant that does not exist |
| A caller without the permission could learn whether a body was valid | The order of the checks: the permission comes before the query, the headers and the body, and the body is not read before it |
| A failed publication was answered as a success | The status of the answer says how the publication ended |
| A save answered with the newest revision, which could be another author's | A save answers with the revision that it wrote |
| Lists were cut without saying so | A list holds at most 200 items and says whether it is complete |
| Text could contain line breaks that only some programs show | One rule for all stored text, which repairs nothing |
| The interface accepted a hostname in any spelling, and stored another | It takes the one spelling, and says how the name must be written |
| A statement could be made from text, and a store taken out of the ports, by code that is no use case | Both are closed by types, with examples that must not compile; the `policy` gate searches the sources behind them |
| The test that compares two tenants missed two statements that were broken on purpose | It was rebuilt with three neighbours, and now runs against broken statements each time |
| The adapter to D1 used a wrapper that could turn a statement that took effect into an error, and could stop the Worker | The adapter uses the bindings of the runtime, reads the one number that the port promises, and classifies errors by what they say |
| Nothing showed that the stand-ins of the tests behave as the adapters do | What the ports promise is written once and asked of both: 56 promises of SQL and of the bucket, of the adapters in the local runtime by a probe |
| A failure inside a Worker was answered by the runtime, with the text of the error | Both Workers answer every failure themselves |
| A script of another origin could not read the validator of a document | The public answers name it as readable |
| The checks of the `policy` gate had no tests | Each rule has planted defects that must be reported |

What was found and not changed is listed as a limit on the design pages
and in the changelog.

Planted defects — eleven, one at a time, each restored afterwards — are
listed with their results in `docs/src/design/testing.md`.

### Continuous integration

The workflow `CI` runs `python3 tools/gate.py` on every push to `main`,
with the oldest versions of Python and Node.js that the documentation
promises.

| Run | Commit | Result |
|---|---|---|
| 52820150579 | `65c03cf`, the first on which the foundation is complete | Every gate holds, in eight minutes from an empty cache: the pinned tools built from source, 236 tests and three examples that must not compile, 113 cases of the checks, 178 checks end to end |
| 52822821586 | `36068e4`, with the correction below | Every gate holds. The three modules have the same SHA-256 digests as on the architect's machine |

The first run found something that no gate had asked for. Its modules
were a few hundred bytes smaller than the same modules on the architect's
machine: a module named folders of the machine that built it, the home
directory of its builder among them. The release profile now keeps such
paths out, and the `wasm` gate fails for a module that names one. It was
tried on the modules as they had been built before, and failed for each.
Since then one commit gives the same modules, byte for byte, in both
places.

### What the evidence does not cover

- **The real platform.** Nothing ran on an account. The milestone
  *Evidence on the real platform*.
- **Time and cost.** Nothing was measured but the size of the modules.
- **A reader who will build on it.** Unit 001-01.
- **A reviewer from outside the project.** The milestone *Hardening*.
