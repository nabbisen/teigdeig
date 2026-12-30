# 0011 — Identifiers say what they identify and are never secrets

**Status.** Accepted

## Context

Tenants, sites, entries, releases and principals need identifiers that are
made without a central counter, are safe in a URL, a key of the bucket and
a log line, and are hard to confuse with one another: passing the
identifier of a site where the identifier of a tenant is expected should
not compile, and should not parse.

## Decision

1. **An identifier is 128 bits**: 48 bits of time in milliseconds and 80
   bits of randomness, the layout that ULID uses. Identifiers made later
   sort later.
2. **It is written as a prefix, an underscore and 26 characters** of
   Crockford's base 32, in lower case: `ten_01jz3k8m5qx7r2v9w4c6n0p1ad`.
   The prefix says the kind:

   | Prefix | Kind |
   |---|---|
   | `ten` | Tenant |
   | `sit` | Site |
   | `prn` | Principal |
   | `ent` | Entry |
   | `pub` | Publication |
   | `rel` | Release |

3. **One spelling only.** Parsing accepts exactly the canonical form:
   lower case, the right prefix, 26 characters of the alphabet, a value
   that fits 128 bits. There is no second spelling of the same
   identifier, so comparing text compares identifiers.
4. **Each kind is its own type.** A function that takes a `TenantId`
   cannot be given a `SiteId`.
5. **An identifier is never a secret and never a permission.** Knowing an
   identifier grants nothing ([0010](0010-authorization.md)). Whatever
   must be unguessable — a token, a key — is a different thing, made and
   stored differently.
6. **An identifier is never reused and never changed**, not when a tenant
   is renamed and not when its data moves.
7. **Names are not identifiers.** A slug is a name for people, unique
   where it has to be, and it can change. Storage, keys and references
   use identifiers.

## Alternatives

- **UUID version 7.** The same information. Its spelling carries no kind,
  has two cases, and is longer.
- **Sequential integers.** Small, but they need a counter, reveal counts,
  and invite guessing.
- **The slug as the identifier.** Readable, and it turns every rename
  into a migration.

## Consequences

- A log line or a key says what kind of thing it names.
- An identifier reveals roughly when its object was made. This is
  accepted. Where even that must not be public, the identifier is not
  published.
- Identifiers are made from a clock and a source of randomness, which are
  ports. The tests use fixed ones, so their identifiers are the same in
  every run.

## Revisit when

A kind needs more than one creation in a millisecond to keep its order.
ULID's monotonic variant covers that.
