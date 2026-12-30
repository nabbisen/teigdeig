# 0009 — The registry and the tenant data are two databases

**Status.** Accepted

## Context

The system keeps two kinds of canonical data:

- **The registry**: which tenants exist, which sites they have, which
  hostname belongs to which site, who the principals are and what they may
  do in which tenant. It answers "who is who, and whose is what".
- **Tenant data**: what a tenant made — entries, revisions, publications,
  releases.

[0008](0008-tenant-data-and-its-placement.md) leaves open where tenant data
will live: in one shared database, or in a database of each tenant's own.
The registry cannot follow a tenant into its own database, because the
registry is what finds that database.

If both kinds started in one database, statements would join them, because
a join is convenient. Every such join would have to be found and taken
apart on the day a tenant's data moves.

## Decision

1. The registry and the tenant data are separate databases from the first
   migration on, each with its own folder of migrations.
2. No statement names tables of both. No foreign key crosses. A reference
   from one to the other is an identifier, and the application checks it,
   in the registry first.
3. The registry holds no content. Tenant data holds no identity: a row
   that records who did something records the principal's identifier and
   nothing else about them.
4. The `studio` Worker is bound to both databases. The `delivery` Worker
   is bound to neither ([0005](0005-planes-and-workers.md)).
5. The registry is the only authority on which tenant a site or a hostname
   belongs to. Whatever else repeats that fact — a row of tenant data, an
   object in the bucket — is a copy and loses against the registry.

## Alternatives

- **One database until a second is needed.** Cheaper today: one binding,
  one migration folder, joins. It moves the cost to the worst moment, when
  real tenants exist and their data has to be moved under load.
- **Three databases, with identity apart from the registry.** Principals
  and their credentials may well deserve a store of their own. That is
  decided with identity itself; nothing in the foundation depends on it.

## Consequences

- An operation that touches both — creating a site, for example — is not
  one transaction. Such operations are written as an ordered sequence of
  steps in which every intermediate state is safe and every step can be
  repeated. [The tenancy page](../design/tenancy.md) gives the sequences.
- Removing a tenant will be a process, not a statement. It is not built
  in 0.1.0, and nothing is ever deleted yet.
- The tests run the two sets of migrations into two separate SQLite
  databases, so a statement that names a table of the other one fails.

## Revisit when

Never as such. The decision of identity may add a third store.
