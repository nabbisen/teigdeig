# 0008 — One schema for every placement of tenant data; the placement is decided later

**Status.** Accepted

## Context

A tenant's canonical data — entries, revisions, publications, releases —
has to live somewhere, and "where" has consequences for isolation, for
noisy neighbours, for limits, and for recovery.

Checked on 2026-12-31, in Cloudflare's documentation:

- **D1.** One database holds at most 10 GB and processes one query at a
  time. A Worker reaches a database through a binding that its
  configuration declares; about 5,000 bindings fit a Worker. An account
  may hold a million databases. A batch of statements is one
  transaction; there is no transaction that stays open across calls.
  Time Travel restores a whole database to a point in the last 30 days.
- **Durable Objects with SQLite.** One object holds at most 10 GB, has
  its own database and its own single thread, and is reached by a name
  computed at run time; the number of objects is not limited. The storage
  of an object can be restored to a point in the last 30 days. The
  `worker` crate binds this storage, and since 0.10.0 its synchronous
  transactions.

The candidates:

| Placement | Isolation | Neighbours | Operation |
|---|---|---|---|
| One shared D1 database | By a condition in every statement | Share one thread and 10 GB | Simplest: one schema, one console, one backup |
| One D1 database for each tenant | Physical | None | A binding for each tenant, changed by deployment; migrations fan out |
| One Durable Object for each tenant | Physical | None | Addressed at run time; migrations happen on first use; queries across tenants need an aggregate |
| Groups of tenants in shared databases | By condition, within a group | Within a group | In between, with re-grouping to manage |

The materials that the project started from compared the D1 variants and
asked for measurements before a choice. They did not consider Durable
Objects, which are the platform's own answer to "a small database for
each tenant".

The choice needs measurements on the real platform, and the owner's
decision, because it sets a security boundary. The foundation must run
before either exists.

## Decision

1. **The code reaches tenant data only through a handle that is opened
   for one tenant.** No function takes "the database"; no statement can
   be written that spans tenants, because no handle spans them.
2. **The schema is the same for every placement.** Every row that a
   tenant owns carries the tenant's identifier. Every primary key and
   every foreign key of such a table includes it. A row of one tenant
   cannot reference a row of another, in any placement.
3. **Every statement on tenant data binds the tenant's identifier**, in a
   shared database because it must, and in a database of the tenant's own
   as a second lock: a request that was routed to the wrong database
   finds nothing and can change nothing.
4. **The statements are plain SQLite.** The same catalogue of statements
   runs on D1, on a Durable Object's storage and on SQLite itself, where
   the tests run it.
5. **The registry records each tenant's placement.** Moving a tenant does
   not change its identifier, its hostnames or its public addresses.
6. **0.1.0 uses one shared D1 database for the data of all tenants.** It
   is the simplest placement that is safe under rules 1 to 3.
7. **The default placement for real tenants is decided before the first
   real tenant exists**, by an RFC with measurements, and by the owner.
   The architect's expectation, to be tested, is that one Durable Object
   for each tenant is the better end state: isolation and recovery for
   each tenant by construction, no shared limit, no bindings to manage.

## Alternatives

- **Decide for the shared database for good.** Simple, and enough for the
  first hundred tenants. It makes isolation depend on discipline alone,
  gives all tenants one 10 GB limit and one thread, and makes restoring
  one tenant an extraction from a restore of everyone.
- **Decide for Durable Objects now.** Probably where this ends. Not
  chosen today, because the transaction support in the `worker` crate is
  days old, because nothing has been measured, and because the decision
  is the owner's.

## Consequences

- The statements carry an identifier that a physically separate
  placement would not strictly need. That redundancy is the point.
- The decision can be made late and cheaply: it changes an adapter, not
  the schema, the statements or the domain code.
- No report may be written as a query across tenants. What the platform
  needs to know about all tenants is kept in the registry or collected
  into an aggregate.
- A test reads the catalogue of statements and fails for a statement on
  a tenant table that does not bind the tenant.

## Revisit when

This record is finished by the RFC of rule 7. That RFC is scheduled in
[the roadmap](../project/roadmap.md), before any real tenant.
