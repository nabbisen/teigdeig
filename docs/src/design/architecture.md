# Architecture

This page shows the whole system at once: its parts, what each may reach,
and how a piece of content travels from a member's request to a reader of
the public site. The pages that follow go into each part. The reasons are
in [the decision records](../adr/index.md).

## The shape

```text
        members, operators                              the public
               │                                            │
               ▼  the studio's hostnames                    ▼  every other hostname
   ┌───────────────────────┐                    ┌───────────────────────┐
   │     Worker: studio    │                    │    Worker: delivery   │
   │                       │                    │                       │
   │  control + authoring  │                    │  hostname → site      │
   │  sign-in, permissions │                    │  site → release       │
   │  publication          │                    │  path → document      │
   └───┬───────┬───────┬───┘                    └───────────┬───────────┘
       │       │       │ writes                             │ reads
       ▼       ▼       ▼                                    ▼
   ┌───────┐ ┌───────┐ ┌──────────────────────────────────────────┐
   │  D1   │ │  D1   │ │        R2: bucket of published releases  │
   │ regi- │ │ tenant│ │  host bindings · site pointers           │
   │ stry  │ │ data  │ │  manifests · documents                   │
   └───────┘ └───────┘ └──────────────────────────────────────────┘
```

There are **three planes** of responsibility and **two programs**
([0005](../adr/0005-planes-and-workers.md)).

- The **control plane** manages tenants, sites, hostnames, principals and
  memberships.
- The **authoring plane** is where members write content and publish.
- The **delivery plane** answers the public.

Control and authoring run in the `studio` Worker: they have the same
callers and the same stores. Delivery runs in the `delivery` Worker, and
that Worker has exactly one binding: the bucket of published releases. It
has no database, no secret, and none of the studio's code is linked into
it. *The public path cannot read a draft* is therefore not a property of
careful handlers; it is a fact about the configuration and the dependency
graph, and a gate checks both.

## The stores

| Store | Holds | Written by | Read by |
|---|---|---|---|
| **Registry** (D1) | Principals, tenants, sites, memberships, hostnames | studio | studio |
| **Tenant data** (D1) | Entries, revisions, publications, releases | studio | studio |
| **Bucket of published releases** (R2) | Host bindings, site pointers, manifests, documents | studio | delivery, studio |

The registry and the tenant data are two databases from the first
migration on, and no statement names tables of both
([0009](../adr/0009-two-databases.md)). The registry says *who is who and
whose is what*; tenant data is *what a tenant made*. Keeping them apart is
what lets a tenant's data move to a database of its own later without
taking joins apart ([0008](../adr/0008-tenant-data-and-its-placement.md)).

The only way from private to public is a publication. Everything in the
bucket is public by definition.

## The code

```text
workers/delivery ──► teigdeig-delivery ───────────────┐
                                                      ├──► teigdeig-core
workers/studio ──┬─► teigdeig-api ──► teigdeig-app ───┘
                 └─► workers/adapters ──► teigdeig-app

for tests only, beside them:
teigdeig-port-contracts   what the ports promise, as checks
teigdeig-testkit          the doubles of the ports, and the tests across crates
workers/probe             asks the adapters for those promises, in the runtime
```

| Crate | What it holds | Platform? |
|---|---|---|
| `teigdeig-core` | The domain: identifiers, hostnames, slugs, the rule for text, schemas and validation, permissions and proofs of access, the formats of a release, the states of a publication, building documents. No input or output, no clock, no randomness. | No |
| `teigdeig-delivery` | The public path: from a request and the small objects of the bucket to an answer. | No |
| `teigdeig-app` | The ports (SQL, bucket, clock, randomness), the catalogue of SQL statements, the use cases of control, authoring and publication. | No |
| `teigdeig-api` | The studio's HTTP interface: routes, sign-in, bodies, views, problem documents. | No |
| `workers/adapters` | The adapters of the ports to the runtime: SQL on D1, the bucket on R2, the clock, the random generator. No decisions. | Yes |
| `workers/delivery`, `workers/studio` | The entry points. The public Worker has a reader of its own, which can only read. No decisions. | Yes |
| `teigdeig-port-contracts` | What the SQL port and the bucket port promise, written once as checks. | No |
| `teigdeig-testkit` | Test doubles (SQLite itself behind the SQL port, a bucket in memory, fault injection) and the tests that cross crates. | No |
| `workers/probe` | A Worker that is no part of the product: it asks the adapters for the promises of their ports and reports. | Yes |

Dependencies point one way ([0013](../adr/0013-crates-and-their-direction.md)).
Only the crates under `workers/` depend on the runtime, so everything that
decides anything is tested natively, in milliseconds, with failures
injected at any step. What is proved there is proved on doubles of the
stores; the contracts of the ports are what ties the doubles to the
adapters ([testing](testing.md#the-contracts-of-the-ports)). The `policy`
gate holds a list of what each crate may depend on; a dependency that is
not on the list fails the gate.

## How a request is answered

### A member writes

```text
request ─► studio Worker ─► teigdeig-api
             1. the studio's hostname?                    no ─► 404
             2. signed in?                                no ─► 401
             3. an address, and its method?               no ─► 404 / 405
             4. a member of the tenant?                   no ─► 404
                  └─ yes: a session — the proof of access
                the role has the permission of the address?   no ─► 403
             5. the query and the headers that it needs?  no ─► 400
             6. a body of JSON, of an allowed length?     no ─► 415 / 411 / 413
                  └─ only now is the body read
             7. one object with the right members?        no ─► 400 / 422
           ─► teigdeig-app: one use case
             8. the permission again, where the data is opened
                statements on the tenant's data, each bound to the tenant
                are the values acceptable, and does the state allow it?
                                                          no ─► 422 / 409
```

Step 4 is where access to a tenant begins to exist. The use cases take a
*session* and no stores beside it: the session carries the ports that it
was opened on. A tenant's data can only be opened with one, and a handler
that did not authorize has none: the compiler refuses to make a session
from its parts ([0010](../adr/0010-authorization.md),
[0020](../adr/0020-proofs-bound-to-their-stores.md)).
[Tenancy](tenancy.md) describes the mechanism, and
[security](security.md#what-the-compiler-holds-and-what-is-trusted) says
what is trusted beyond the compiler.

The order is a rule of its own: **nobody is told anything about a request
before it is known that they may make it.** A member without the
permission gets 403 for a body that is broken, too, and the body is not
even read; whether it was valid is not theirs to learn. The permission is
asked twice on purpose — at the address, so that the order holds, and in
the use case, so that no handler can forget it. [The
reference](../reference/development-api.md) gives the order as callers
see it.

### A member publishes

```text
requested ─► validating ─► building ─► uploading ─► verifying ─► activating ─► published
    │                                                                │
    └─ the content to publish is frozen here            the pointer is replaced here,
                                                        in one conditional write
```

Each step is stored before the next begins, and each can be repeated
without harm. Whatever fails, and whenever, the site serves either the old
release or the new one, complete. A publication can fail only before the
pointer is touched; from there on it can only be finished.
[Publication](publication.md) gives the steps and the argument.

### Anybody reads

```text
request ─► delivery Worker ─► teigdeig-delivery
             1. host binding of the hostname      none ─► 404
             2. pointer of the site               no release ─► 404
             3. manifest, checked by its digest
             4. the document of the path          none ─► 404
                the reader has it already         ─► 304
                checked by its size and digest ─► streamed
```

Nothing is computed and no database is asked. [Delivery](delivery.md) has
the details, and what this costs.

## What keeps a tenant apart

Isolation is not one mechanism. Each layer assumes that the one above it
has a defect:

1. **The hostname decides the site**, and only a hostname that the registry
   has bound has a binding ([0012](../adr/0012-hostnames.md)).
2. **A tenant in an address is a claim.** It chooses which membership is
   looked up, and never selects data by itself.
3. **A tenant's data is opened with a session**, which is made where the
   registry was asked and nowhere else, and reaches the stores whose
   registry that was. One statement decides about it: the principal, the
   tenant, the membership and the state of each are read together, so no
   change between two reads can make a session that was never true.
4. **Every statement on tenant data binds the tenant's identifier**, and a
   test fails for a statement that does not. Statements exist only in one
   catalogue; no other code can make one.
5. **Every key of tenant data includes the tenant**, primary and foreign,
   so a row of one tenant cannot reference a row of another.
6. **What belongs to a tenant in the bucket has the tenant in its key**,
   and what the platform alone reads — a pointer, a manifest — names its
   tenant inside as well; a reader compares the two. Two kinds of object
   differ, each for a reason. The binding of a hostname has the hostname
   as its key, because the hostname is all that a public request brings;
   it names its tenant inside. A public document names no tenant inside,
   because the public reads it; it is reached only through a manifest
   that does.
7. **The public Worker cannot reach canonical data at all.**

## What is not there yet

The foundation is deliberately thin. Not built, and scheduled in [the
roadmap](../project/roadmap.md): real sign-in and sessions, the pages of
the studio, an audit log, media, schemas of a tenant's own, a cache in
front of delivery, quotas and limits by plan, removal of anything
(members, hostnames, entries, tenants), and everything that operating the
service for others needs. Nothing is ever deleted in 0.1.0.

## Limits of the platform that shape the design

Checked in Cloudflare's documentation on 2026-12-31; the numbers that
matter are repeated in the decision records that rest on them.

| Fact | Consequence |
|---|---|
| A Worker has 128 MB of memory and no threads | Delivery streams a document and never holds one. A publication holds the documents of its release while it builds, which is one reason why a release is limited to 8 MiB. Small objects are capped at 1 MiB |
| A request may make a limited number of calls to the stores, and has limited time | The work of a publication is bounded before it starts: 201 documents, 8 MiB |
| A D1 batch is one transaction; no transaction stays open across calls | Every change to a database is one statement or one batch |
| A number of more than 53 bits does not pass between a Worker and D1 unchanged | Identifiers are text; the adapters refuse a larger integer, in and out |
| A database and an object store cannot share a transaction | Publication is a state machine with repeatable steps |
| R2 is strongly consistent and supports conditional writes | The pointer of a site can be the one authority on what is served |
| R2 accepts one write a second for one key | One publication at a time for a site |
| A bucket cannot be given to a customer's hostname | Every public request passes the `delivery` Worker |
