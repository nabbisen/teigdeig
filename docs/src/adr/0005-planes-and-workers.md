# 0005 — Three planes, two Workers; delivery cannot reach canonical data

**Status.** Accepted

## Context

The system has three kinds of work with different callers and different
needs:

- **Control**: tenants, sites, hostnames, people and their memberships.
  Called by the platform's operators and by tenant owners.
- **Authoring**: content, revisions, publication. Called by a tenant's
  members.
- **Delivery**: answering the public. Called by anyone, at any rate.

The worst mistakes that the system can make are of two kinds: one tenant's
data reaching another tenant, and unpublished data reaching the public.
The second kind should not depend on every public handler being written
correctly.

A plane is a matter of responsibility. How many programs run the planes is
a separate question.

## Decision

1. The three planes are kept apart in the code: separate crates for what
   the public path does and for what the authenticated paths do
   ([0013](0013-crates-and-their-direction.md)).
2. There are two Workers.
   - **`delivery`** answers the public. It has exactly one binding: the
     bucket of published releases. It has no binding to any database, and
     the code of the control and authoring planes is not linked into it.
   - **`studio`** answers authenticated callers. It hosts the control
     plane and the authoring plane as separate classes of routes with
     separate permissions. It has the databases and the same bucket.
3. The only way from private to public is a publication
   ([0006](0006-releases-and-activation.md)): the `studio` Worker writes
   into the bucket, and the `delivery` Worker reads what was written.
4. Everything in the bucket of published releases is public by
   definition. Nothing private is ever written there: no draft, no
   identity of a person, no internal note.
5. The `studio` Worker answers only on the hostnames that its
   configuration names. The `delivery` Worker answers on every other
   hostname, and serves only what the registry has bound
   ([0012](0012-hostnames.md)).

## Alternatives

- **One Worker for everything.** Fewer parts. But then every public
  request runs in a program that holds the databases, and "the public
  cannot read a draft" is true only as long as no public handler has a
  mistake.
- **Three Workers, one for each plane.** The control and authoring planes
  have the same callers, the same authentication and the same data
  stores; splitting them now would add a boundary without a threat that
  it stops. The split remains possible, because the code is already
  separate.

## Consequences

- "The public path cannot read canonical data" is a fact about the
  configuration and the dependency graph, and the `policy` gate checks
  both.
- A failure, an overload or a bad deployment of `studio` does not stop
  the delivery of releases that are already published.
- Public traffic never touches a database, so it cannot slow authoring
  down, whatever its volume.
- Public state that the registry owns — which hostname belongs to which
  site — has to be projected into the bucket, and the projection has to
  be kept right. [The publication page](../design/publication.md) and
  [the tenancy page](../design/tenancy.md) say how.
- Two Workers are built, configured and run locally. The tools hide the
  difference.

## Revisit when

- The operators' console becomes a product surface of its own. Then a
  third Worker, on its own hostname with its own authentication, is the
  likely step.
- A public feature needs data that is not a published document — search,
  for example. It gets a design that keeps rule 3; it does not get a
  database binding on `delivery`.
