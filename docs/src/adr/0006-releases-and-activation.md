# 0006 — Immutable releases, activated by one pointer per site

**Status.** Accepted

## Context

A tenant's public content changes when the tenant publishes, and at no
other time. The public reads far more often than a tenant writes. Three
things must hold whatever fails and whenever:

- The public never sees a half-written state.
- A failed publication leaves the site exactly as it was.
- Going back to an earlier state is quick and certain.

The stores at hand are a database, which is transactional, and an object
store. A write to the two cannot be made one transaction. Checked on
2026-12-31: R2 is strongly consistent, so an object that was written is
read by every later read; a write of one object is atomic; a write can be
made conditional on the version of the object that it replaces; R2
verifies a SHA-256 checksum that the writer supplies; one key accepts one
write a second.

## Decision

1. **A release is immutable.** A publication produces a release: a
   manifest and the objects that it names. Neither is ever changed after
   it was written.
2. **Objects are addressed by their content.** The key of an object
   contains the SHA-256 digest of its bytes. An object that did not
   change between two releases is stored once. Objects are never shared
   between tenants.
3. **One pointer for each site says which release is served.** It is the
   only object of a site that is ever replaced. Activation is the
   replacement of that one object, made conditional on the version that
   the writer read. Rollback is the same step with an earlier release.
4. **The pointer is written only after verification.** Every object of
   the manifest is confirmed to exist with the expected size and digest
   before the pointer changes.
5. **A publication is a state machine with durable steps.** Its state is
   stored in the tenant's database. Every step can be repeated without
   harm, so an interrupted publication is continued, not restarted.
6. **One publication at a time for a site.** A second request while one
   is open is refused, or returns the open one when it carries the same
   idempotency key.
7. **The pointer changes through a publication and through nothing
   else.** Publishing a new release and going back to an earlier one are
   two kinds of the same thing, with one history.
8. **The database says what was intended; the pointer says what is
   served.** A publication that is interrupted between the two is
   completed from the pointer: if the pointer already names the release,
   the database is brought up to date; if not, the pointer is written.
9. **A publication can fail only before its activation begins.** "Failed"
   means that the site serves what it served before, and that is certain
   only while the pointer is untouched. From the step that writes the
   pointer on there is one way, forward: the step is repeated until it is
   done. The record of a failure names the states in which it may be
   made, and no other.
10. **The work of a publication is bounded before it starts.** How much a
    publication reads, builds and writes is limited by what its request
    froze, which is counted and measured before any of it is read.

The formats, the keys and the exact order of the steps are in
[the publication page](../design/publication.md) and in
[the layout of the bucket](../reference/published-layout.md).

## Alternatives

- **Write changed documents in place.** No pointer and no manifest. A
  failure in the middle leaves the public with a mix of old and new;
  there is nothing to go back to.
- **A new copy of everything for each release, under a release
  prefix.** Simple, and without content addressing. Every publication
  rewrites every object, and the cost of a publication grows with the
  size of the site instead of the size of the change.
- **The pointer in the database, read by delivery.** One authority and
  no projection. But delivery would then depend on the database for
  every request, against [0005](0005-planes-and-workers.md).
- **The pointer in Workers KV.** Fast to read everywhere, but eventually
  consistent: a change may take a minute or more to be seen, and a write
  cannot be made conditional. It may serve later as a cache in front of
  the pointer, with a stated delay; it cannot be the pointer.

## Consequences

- A release is all or nothing by construction, and rollback does not
  rebuild anything.
- Published objects never change, so they may be cached without limit by
  their digest. Only the pointers are ever stale, and for a stated time.
- A failed publication can leave objects that no release names. They
  cost storage and nothing else, and are collected later by a process
  that follows the retained manifests. Collection is not built in 0.1.0:
  nothing is deleted yet.
- A request that misses every cache reads three small objects before the
  document: the pointer of the hostname, the pointer of the site, the
  manifest. Caching them is the subject of a later RFC, together with
  the stated delay.
- The manifest lists every document of a site. Very large sites will
  need a manifest in parts. 0.1.0 limits the number of documents of a
  release instead.

## Revisit when

- Measurements on the real platform show that reading the pointers costs
  too much time or money even with a cache in front.
- A site needs more documents than one manifest can list.
