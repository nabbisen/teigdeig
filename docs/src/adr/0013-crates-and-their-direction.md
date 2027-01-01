# 0013 — A pure core, ports and adapters; one direction of dependency

**Status.** Accepted

**Changed by [0020](0020-proofs-bound-to-their-stores.md)** in rule 8: the
key that opened a port was handed to whatever implemented the ports, and
could be passed on. A port hands its store out sealed instead, and no
key exists. Decided on 2026-12-31, and built on 2027-01-01 (RFC 003,
unit 003-04).

## Context

Most of teigdeig is computation that has nothing to do with Cloudflare:
identifiers, hostnames, validation of content, the table of permissions,
the formats of a release, the steps of a publication. The platform appears
at the edges: a database, an object store, a clock, a source of
randomness, HTTP.

Code that calls the platform can only be run inside the platform's
runtime, which is slow to start and awkward to make fail on purpose. The
properties that matter most here — isolation, the integrity of a release —
have to be tested by making things fail at every possible moment.

[0005](0005-planes-and-workers.md) also requires that the public path
cannot reach canonical data. That has to be true of what is linked into
the `delivery` Worker, not only of what it calls.

## Decision

1. The workspace has these crates, and dependencies point only downward
   in this list:

   | Crate | What it holds | May depend on |
   |---|---|---|
   | `workers/delivery` | The public Worker: reading the bucket, the entry point | `teigdeig-delivery`, `teigdeig-core`, `worker` |
   | `workers/studio` | The authenticated Worker: the entry point, and the ports on its bindings | `teigdeig-worker-adapters`, `teigdeig-api`, `teigdeig-app`, `teigdeig-core`, `worker` |
   | `workers/adapters` | The adapters of the ports: SQL on D1, the bucket on R2, the clock and the random generator | `teigdeig-app`, `teigdeig-core`, `worker` |
   | `teigdeig-api` | The studio's HTTP interface: routes, JSON, problem details, sign-in | `teigdeig-app`, `teigdeig-core` |
   | `teigdeig-app` | Ports, the catalogue of SQL statements, the stores, the use cases of control, authoring and publication | `teigdeig-core` |
   | `teigdeig-delivery` | The public path: from a request and the small objects of the bucket to an answer | `teigdeig-core` |
   | `teigdeig-core` | The domain: identifiers, hostnames, content, permissions, release formats, publication states | — |

   Three crates stand beside them and exist for tests. Product code never
   depends on them, and the `policy` gate refuses it if it does:

   | Crate | What it holds |
   |---|---|
   | `teigdeig-port-contracts` | What the ports promise, as checks that can be asked of whatever stands behind a port |
   | `teigdeig-testkit` | The test doubles of the ports, and the tests that cross crates |
   | `workers/probe` | A Worker of its own that asks the adapters for the promises of their ports, in the runtime |
2. **`teigdeig-core` does no input or output.** It reads no clock and
   makes no random number. Its functions are synchronous and their results
   depend on their arguments alone.
3. **The platform is reached through ports**: traits for the SQL executor,
   the bucket, the clock and the source of randomness. The use cases are
   written against the ports and do not know what is behind them.
4. **Only the crates under `workers/` depend on `worker`.** They contain
   the adapters and the entry points, and no decisions.
5. **Nothing on the public path depends on `teigdeig-app`,
   `teigdeig-api` or the adapters**, directly or through another crate.
   The public Worker has a reader of its own, which can only read. The
   `policy` gate reads the dependency graph and fails otherwise.
6. **A port has one adapter in production and one in the tests.** The SQL
   port is backed by D1 in the Worker and by SQLite itself in the tests,
   so the tests run the statements that production runs.
7. **Both adapters of a port are held to one contract.** What a port
   promises is written once, as checks. The tests ask the doubles for all
   of it; the probe asks the adapters for the same in the runtime. What is
   proved on the doubles is claimed of the Workers only as far as that
   goes ([testing](../design/testing.md#the-contracts-of-the-ports)).
8. **Where a rule of this record can be a type, it is one.** A statement
   is a value that only the catalogue makes. A port opens only with a key
   that only a use case holds. A session for a tenant is made only by the
   function that read the membership. Each is an example that must not
   compile, which the tests keep. The checks of the `policy` gate are the
   net behind the types.

## Alternatives

- **One crate with modules.** Fewer files. The rules above would be
  conventions that a single `use` line breaks without anyone noticing.
- **A store trait for every kind of data, each with an in-memory
  implementation.** The classic shape. It needs two implementations of
  every query to be kept alike, and the in-memory one is the one that the
  tests would prove correct. One SQL port with the real engine behind it
  in the tests is less code and proves more.
- **A web framework inside the Worker.** The routes are few, and a
  framework would be the largest dependency of the product. A small
  router of our own is enough for now.

## Consequences

- The use cases, the public path and the HTTP interface run in ordinary
  tests in milliseconds, with failures injected at any step.
- The adapters are the only code that is not covered that way. They are
  kept thin; the probe asks them for every promise of their port in the
  local runtime, and the end-to-end journey runs through them.
- The local runtime is not the platform. What the probe shows there has to
  be shown again on the platform before real tenants depend on it; the
  probe is made to be run there.
- There are more crates than a project of this size would otherwise have.
  The boundaries are what the crates are for.

## Revisit when

A crate grows a second responsibility: then it is split along it. The
direction of the arrows does not change.
