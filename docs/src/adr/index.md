# Decision records

A decision record states one decision that shapes the architecture: what
was decided, why, what else was considered, and what would make us look at
it again. Records are short on purpose. The reasoning that needs room is in
the design pages and in the RFCs; a record points there.

## The form

Every record has the same parts:

- **Status** — one of the five words below.
- **Context** — the facts and the forces. Facts that were checked say where.
- **Decision** — what we do, in sentences that can be tested.
- **Alternatives** — what else was considered and why it was not chosen.
- **Consequences** — what follows, including what gets harder.
- **Revisit when** — the observation that reopens the decision.

## The status words

| Status | Meaning |
|---|---|
| Proposed | A direction with reasons. Nothing may be built on it yet. |
| Accepted | In force. The code and the documents follow it. A record that is accepted and not built yet says so, here and in its first lines |
| Deferred | Deliberately not decided yet. The record says what decides it. |
| Rejected | Considered and not chosen. Kept so that it is not proposed again unknowingly. |
| Superseded | Replaced by a later record, which it names. |

A record is never deleted and never rewritten to say something else. A
decision that changes gets a new record, and the old one becomes
*Superseded*.

## Who decides

The architect writes the records. The owner has the final word on every one
of them, and their explicit word is needed before a record becomes
*Accepted* where it changes a goal of the project, a security boundary, a
compatibility promise, or a major choice of technology. The records of the
foundation were accepted under the assignment of the project's start, which
asked for an architecture and a first implementation; they are all open to
the owner's review, and [the roadmap](../project/roadmap.md) lists what
waits for the owner.

## The records

| No. | Decision | Status |
|---|---|---|
| [0001](0001-record-decisions.md) | Decisions are recorded, and how | Accepted |
| [0002](0002-the-architect-builds-the-foundation.md) | The architect builds the foundation | Accepted |
| [0003](0003-rust-on-cloudflare-workers.md) | Rust, compiled to WebAssembly, on Cloudflare Workers | Accepted |
| [0004](0004-own-content-core.md) | teigdeig owns its content core; no third-party CMS inside | Accepted |
| [0005](0005-planes-and-workers.md) | Three planes, two Workers; delivery cannot reach canonical data | Accepted |
| [0006](0006-releases-and-activation.md) | Immutable releases, activated by one pointer per site | Accepted |
| [0007](0007-delivery-through-a-worker.md) | Public delivery goes through a Worker, which owns the hostname decision | Accepted |
| [0008](0008-tenant-data-and-its-placement.md) | One schema for every placement of tenant data; the placement is decided later | Accepted |
| [0009](0009-two-databases.md) | The registry and the tenant data are two databases | Accepted |
| [0010](0010-authorization.md) | Permissions, role presets and proofs of access; refuse by default | Accepted |
| [0011](0011-identifiers.md) | Identifiers say what they identify and are never secrets | Accepted |
| [0012](0012-hostnames.md) | One spelling for a hostname; the registry alone says whose it is | Accepted |
| [0013](0013-crates-and-their-direction.md) | A pure core, ports and adapters; one direction of dependency | Accepted |
| [0014](0014-development-sign-in.md) | Sign-in for development only, until identity is decided | Accepted |
| [0015](0015-gates-and-tools.md) | Eight gates, one command; tools in Python without dependencies | Accepted |
| [0016](0016-provisional-public-contract.md) | The first public contract is small, static and provisional | Accepted |
| [0017](0017-schedule-and-versions.md) | A schedule without dates; versions and the release cycle | Accepted |
| [0018](0018-the-baseline-needs-no-payment.md) | The baseline needs no payment | Accepted |
| [0019](0019-how-html-is-made.md) | How HTML is made: a small builder of our own | Accepted |
| [0020](0020-proofs-bound-to-their-stores.md) | A proof of access is bound to the stores that it was read from | Accepted; built in part: the sealed stores are, the sessions are not built yet |
