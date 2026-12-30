# Departures from the starting documents

The project started from four documents that its owner supplied: a
request for proposals, a project plan, a specification of system
requirements and a discussion of business planning. They gave the concept
and the direction, and asked to be reconsidered rather than followed. They
are not part of this repository.

This page lists where teigdeig went another way, or chose where the
documents left a choice open, so that a reader who knows them is not
surprised. Each entry says what the documents had, what teigdeig does, and
where the reasons are.

## What was kept

Most of the substance was kept, because it was sound:

- the tenant as a boundary of ownership and of security, with an
  identifier that never changes;
- three planes of responsibility: control, authoring, delivery;
- publication as a controlled step that ends in an immutable, verifiable
  release, with a pointer to the active one, and with the states
  *requested, validating, building, uploading, verifying, activating,
  published, failed*;
- the hostname, looked up in the platform's own record, as the only thing
  that decides which tenant answers;
- refusal by default, checks on the server, no trust in what a request
  claims;
- configuration before code: no programs of tenants inside the platform;
- portability, accessibility and honesty about limits as properties of the
  product;
- the list of non-goals;
- the numbers for scale and speed, as targets to measure against.

## Decided where the documents left it open

| The documents | teigdeig | Why |
|---|---|---|
| No language or framework chosen; "should not be mandated solely by preference" | Rust, compiled to WebAssembly, on Cloudflare Workers | [0003](../adr/0003-rust-on-cloudflare-workers.md) |
| No content management system chosen; two existing ones and "a minimal custom alternative" named as candidates, behind an abstraction | Its own small content core. No third-party system inside | [0004](../adr/0004-own-content-core.md) |
| The planes "may initially share code, Workers, databases" | Two Workers from the first day. The public one has no database | [0005](../adr/0005-planes-and-workers.md) |
| Four possible forms of the pointer to the active release, among them a short time to live and explicit invalidation | One object in the store, read on every request and replaced only on the condition of its version | [0006](../adr/0006-releases-and-activation.md) |
| The topology of the database open: shared, one for each tenant, groups, or a mixture; to be found by a benchmark | One schema that is the same for every answer; a shared database for now; the answer by measurement before the first real tenant | [0008](../adr/0008-tenant-data-and-its-placement.md), [D-10](../requirements/open-decisions.md) |
| Logical domains of data, "not a decision that each must have its own physical database" | Two databases from the first migration: the registry, and the data of tenants | [0009](../adr/0009-two-databases.md) |
| Identifiers "opaque — for example, a UUID" | Typed, prefixed identifiers that sort by time | [0011](../adr/0011-identifiers.md) |
| Fifteen kinds of actor, and a provisional matrix of permissions for eight roles | Eight permissions that the code asks for, and four provisional roles made of them | [0010](../adr/0010-authorization.md), [D-03](../requirements/open-decisions.md) |
| The identity provider open | Still open. A sign-in for development stands in, and cannot be deployed | [0014](../adr/0014-development-sign-in.md), [D-04](../requirements/open-decisions.md) |

## Done differently

### The public side always passes a Worker

**The documents** prefer delivery of immutable objects from storage
through the network's cache, and treat it as an advantage if public
requests never start a Worker — at 100 million requests a month, each
start is paid for. They also warn that this may not be possible with
custom hostnames, and ask for a proof.

**teigdeig** routes every public request through a small Worker that owns
the decision "which hostname is which tenant", and enables no cache in
front of it for now. The releases are immutable, as the documents want.

**Why.** A bucket cannot be given to a customer's hostname, so something
has to map hostnames to tenants; and the platform's cache in front of a
Worker does not include the hostname in its key, so it would serve one
tenant's page for another's. The price is known and written down: [what a
request costs](../design/delivery.md#what-a-request-costs). The cache comes
back as a design of its own, with the tenant in its keys
([0007](../adr/0007-delivery-through-a-worker.md)).

### A schedule without dates

**The documents** keep the request's plan of ten weeks in four phases as
"an initial planning assumption".

**teigdeig** has milestones in an order, each finished when its exit
criteria are met, and no dates — by the owner's instruction at the kickoff
([0017](../adr/0017-schedule-and-versions.md)).

### A walking skeleton instead of a phase of discovery

**The documents** begin with a phase of discovery and a proof of concept,
and want the big choices — the content system, the routing of custom
hostnames, the topology of the database — made on evidence before a
minimum product is built.

**teigdeig** began by building one thin, real path through the whole
architecture, in a way that keeps those choices open or cheap to change.
What the documents wanted proven on the platform is not skipped: it is a
milestone of its own, *evidence on the real platform*, and until then
every such belief is listed as [not
validated](../design/validation.md#not-validated).

**Why.** The brief of the kickoff asked for a real project and a first
implementation, not for another round of planning; and a skeleton shows
which questions matter. The discovery of the *market* that the documents
ask for is not replaced by any of this: it is the owner's, and it is
[D-01](../requirements/open-decisions.md).

### A site is a thing of its own

**The documents** speak of a tenant's content, a tenant's hostnames and
one active release for a tenant, and leave open whether a tenant can have
several sites.

**teigdeig** has a *site*: hostnames, a pointer and releases belong to a
site, and a site belongs to a tenant. Every tenant has exactly one today.
The model costs little now, and the alternative — adding it later under
every key and every address — would cost much
([D-15](../requirements/open-decisions.md)).

### One step before publication, not a workflow

**The documents** describe states of content — draft, in review, changes
requested, approved, published, archived — and several roles around them,
while leaving open whether a review is needed at first.

**teigdeig** has three acts — save, mark ready, publish — and no states of
review. A revision is marked ready or it is not. Two people can be
required by giving the two permissions to two people
([content](../design/content.md), [D-03](../requirements/open-decisions.md)).

### Documents are stored by their digest

**The documents** sketch keys that put every object of a release under the
release.

**teigdeig** stores a document under the digest of its bytes, within the
tenant, and lets the manifest of a release name it. What did not change is
stored once, a publication that is repeated writes nothing twice, and
verifying a release is comparing digests ([the
layout](../reference/published-layout.md)).

### No key-value store

**The documents** allow the platform's key-value store for configuration
and "routing hints", and forbid it for anything that must be consistent.

**teigdeig** does not use it at all. The mapping from a hostname to a
site is read from the object store, which is consistent.

## Words

The documents use some words in more than one sense. teigdeig fixes one
([glossary](../reference/glossary.md)).

| Word | In the documents | In teigdeig |
|---|---|---|
| *Release* | A tenant's published output, and also a version of the product | Only the first. The product has *versions* and *milestones* |
| *Workspace* | Sometimes a tenant, sometimes an account with several sites, sometimes an agency's view | Not used |
| *Principal* | In one place only a person, in another a person or a program | Anyone and anything that can sign in |
| *Preview* | A look at unpublished content, and also an environment for deployment | Only the first |
| *Plane* | Three, in places four or five | Three |

## Not taken up yet

These are in the documents and are neither built nor rejected. They are
requirements with the state *Planned* or *Later*, or open decisions:
real sign-in and invitations; media; kinds of content of a tenant's own;
review, scheduling and preview; a cache; limits and measurement of usage;
export and the closing of a tenant; backups; pages for operators; keys
for programs and calls to a tenant's own systems; search; everything
commercial — plans, entitlements, billing, partners, recognition of
contributions.
