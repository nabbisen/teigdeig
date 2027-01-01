# Tenancy

A tenant is a boundary of ownership and of security. This page says how the
boundary is built, what crosses it and how, and what is left open.

## What a tenant has

| Thing | Where it lives | In 0.1.0 |
|---|---|---|
| The tenant itself: identifier, slug, name, state, placement | Registry | Created by an operator |
| Sites | Registry | One for each tenant, with the slug `main` |
| Hostnames | Registry, with a copy in the bucket | Bound by an operator |
| Members and their roles | Registry | Managed by the tenant's owners |
| Entries, revisions, publications, releases | Tenant data | Written by members |
| Published documents | Bucket, under the tenant's prefix | Written by publications |

A tenant is known by its identifier, which never changes. Its slug is a
name for people and may change ([0011](../adr/0011-identifiers.md)).

## Access is a value

The question "may this principal act in this tenant?" is asked in exactly
one place, and its answer is a value that the rest of the code needs.

```text
open_session(principal, tenant)
    registry, one statement: the state and the placement of the tenant,
                             and the role of the principal in it
                                       ── no row ─────────┐
    core: authorize(tenant, state, principal, membership) ├─► refused: not found
        the membership is for this tenant and principal?  ┘
    └─► TenantSession { the ports, proof of access, placement }
```

- **One statement decides.** The tenant, its state and the membership are
  read together, so no change between two reads can make a session out of
  two moments that never were one. A tenant that does not exist and a
  tenant that the caller is no member of are the same empty answer of the
  same statement, at the same cost.
- `TenantAccess`, the proof, has private fields and one constructor:
  `authorize`. A value of the type exists only where the check was made.
- `TenantSession` wraps the proof together with where the tenant's data
  lives and with the ports whose registry was asked. It is made by
  `open_session` and nowhere else.
- The handle on a tenant's data, `TenantData`, can only be opened with a
  session, and is private to the crate of the use cases.
- Every use case of a tenant takes a session and no ports beside it, and
  begins by asking the session for a permission:
  `session.require(Permission::ContentWrite)?`. It reaches the stores of
  the session's ports, and no others.

Outside the crate of the use cases, the one way to a tenant's session is to
ask `open_session`, which asks the registry of the ports that it is given.
A function that was refused there has no session, so it cannot open a
tenant's data, and the compiler says so. The operator is kept the same way:
`open_operator` compares a principal with the one that the ports name, and
is the one place where an `OperatorSession` is made. These things are kept
shut by types, each with examples that must not compile and that the tests
keep:

| What cannot be written | Because |
|---|---|
| A session, of a tenant or of the operator, that no check made | Its fields are private to one module of the crate of the use cases |
| A store, or who the operator is, reached into by a handler or an adapter | It comes out of the ports sealed, and only the crate of the use cases opens a seal |
| A store, or the operator, of other ports handed out as one's own | A seal names in its type the ports that made it |
| A statement made from text | A statement is a value that only the catalogue makes |

Behind the types there is a net: the `policy` gate searches the sources
and fails when `authorize` or `authorize_operator` is named anywhere but in
the module of the sessions, or when SQL is run as text anywhere above the
adapter. What neither the compiler nor that search can see — that a use case asks for the *right* permission — is
checked by a test that walks every operation of the interface with every
role and compares the answers with the table of permissions. [The page on
security](security.md#what-the-compiler-holds-and-what-is-trusted) names
the places that are trusted and what holds each.

**A tenant in an address is a claim, not an authority.** It chooses which
membership is looked up. A tenant that does not exist and a tenant that the
caller is not a member of are refused identically, byte for byte, and
before anything else of the request is looked at
([0010](../adr/0010-authorization.md)).

**Operators are not members.** The operator's session, `OperatorSession`,
is another type than a tenant's. It opens the operations of the registry —
create a principal, create a tenant, bind a hostname — and no tenant. An
operator asking for a tenant gets the same "not found" as any stranger.

**What a member is shown is what works.** The overview of a tenant lists
the permissions that the session has at this moment: for a suspended
tenant, only the ones that read. A page can decide from it what to offer,
and a test holds the list to what the operations then answer.

## Statements cannot cross

All SQL of the system is in one catalogue, and no other code can make a
statement. Four rules hold for every statement in it:

1. **One database.** A statement belongs to the registry or to the tenant
   data, and names no table of the other. The tests run the two sets of
   migrations into two separate SQLite databases, so a statement that names
   a table of the other one is refused by the engine itself.
2. **The tenant is `?1`.** A statement on tenant data binds the tenant's
   identifier as its first parameter, for every table that it reads or
   writes. The handle supplies that value from the session; the caller of
   the handle cannot choose it.
3. **A rule that a caller can run into is a condition of the statement** —
   a slug that is taken, a revision that moved, a publication that is in
   progress — and the caller is told by the number of rows that changed.
   The constraints of the schema are the second line, not the way a caller
   is answered.
4. **A statement returns a bounded number of rows.** It names one row by
   its key, or it has a limit that is bound. No request can be made to read
   everything that a tenant has stored.

And under all of them, **the schema is the second lock.** Every row of
tenant data carries the tenant's identifier, and every primary key and
every foreign key includes it. A row of one tenant cannot reference a row
of another, even if a statement tried.

Rule 2 is checked in two ways that do not share a weakness.

- **By reading the statements.** A test takes the text of every statement
  apart and fails for one that touches a tenant table without the
  condition, for an insert that writes another tenant than the bound one,
  and for a statement that compares a tenant with any other parameter.
  The test is tried on statements that break the rule, and must find each.
- **By running them.** Every statement that a full journey of a tenant
  runs is run twice: in a database that holds only this tenant, and in one
  that holds three others beside it — one whose identifier sorts after it
  and whose work keeps step with it, one that has finished, and one that
  is in the middle of the same work. Every answer and every row that
  changed must be the same. A statement that sees another tenant in any
  way answers differently somewhere. This test is tried on broken
  statements too, and must find each ([testing](testing.md#checking-the-tests)).

These rules hold in every placement of a tenant's data. Today all tenants
share one database, and rule 2 is what separates them. If a tenant gets a
database of its own later, rule 2 stays as a second lock: a request that
was routed to the wrong database finds nothing and can change nothing
([0008](../adr/0008-tenant-data-and-its-placement.md)).

### Lists never pass for more than they are

0.1.0 has no way to ask for the next part of a list. A list holds at most
200 items and says whether those are all: the statement asks for one row
more than the list holds, which is how the list knows that it was cut.
Every list of the interface carries that statement beside it
(`entries_complete`, `members_complete`, …), so a page or a program cannot
take the first 200 for everything. Paging comes with the content model.

## Two stores, no shared transaction

The registry, the tenant data and the bucket cannot be changed in one
transaction. Every operation that touches two of them is an ordered
sequence in which each intermediate state is safe, and which can be run
again.

### Creating a tenant

1. Look the slug up. **A slug that is taken costs nothing**: nothing is
   written, and the refusal names the tenant that has it, to the operator,
   who may know every tenant.
2. Make the identifiers of the tenant and of its first site.
3. **Write the site's pointer to the bucket, only if absent**: generation
   0, no release.
4. **Write the tenant, the site and the first owner to the registry**, in
   one batch whose statements carry the condition that no tenant has the
   slug. Of two requests for one slug that pass step 1 together, one
   writes and the other changes nothing and is refused like in step 1.

The pointer comes before the rows on purpose. Its key is made of two new
identifiers, so nothing can be there, and until the rows exist nothing
refers to the site. From the moment the site exists, its pointer exists —
and from then on the pointer is never written without the condition that
it is still the version that the writer read.

If the sequence stops after step 3, or loses the race in step 4, a pointer
is left that nothing refers to, under identifiers that are never made
again. It is a few bytes of garbage, and harmless; collecting such objects
belongs to the work on operations. A test stops the sequence at every call
and in both ways, and finds the tenant there completely or not at all.

### Binding a hostname

1. Refuse a reserved hostname, and a site that the tenant does not have.
2. **Insert the hostname into the registry.** The key of the table is the
   canonical hostname, so whoever inserts first holds the name. Finding the
   name held *by the same site* is not a conflict: it is this request, made
   again.
3. **Write the copy to the bucket, only if absent.** If an object is
   already there, it must be exactly the copy of the registry's row;
   anything else is reported as corruption, and nothing is overwritten.

If the sequence stops after step 2, the hostname is held and not served.
Sending the same request again writes the copy. A test stops the sequence
at every call and in both ways: the binding is there completely, or the
same request completes it, and nothing else ever serves the name.

The registry is the only authority. The public Worker reads the copy
because it has no database; the copy is written after the registry's row
and only for that row ([0012](../adr/0012-hostnames.md)).

### Why a binding cannot be removed yet

Removing a binding looks like deleting a row and an object. The danger is a
writer that was delayed. Suppose a request to bind `www.example.org` to
site A stalls between its two steps. Meanwhile the binding is removed, and
the hostname is bound to site B. Then the stalled request wakes up and
writes its copy: the hostname now shows A's content, against the registry.

"Only if absent" does not prevent this once objects can disappear. The fix
needs a version on the binding: a counter in the registry's row that the
copy carries, and a conditional replacement, as the site pointer has. That
design belongs together with the proof that a tenant controls a domain and
with the certificate for it, and is scheduled with them. Until then, a
hostname that was bound stays bound.

## Hostnames

A hostname has one canonical spelling, and only that spelling is stored,
compared and used as a key: lower-case ASCII, labels of letters, digits and
hyphens, at least two labels, no trailing dot, no port. Internationalised
names are accepted in their ASCII form (`xn--…`) only.

The two places that take a hostname treat other spellings differently, on
purpose:

- **The public path** gets a hostname from a browser. It lowers upper case
  and removes one trailing dot, because those are the same name, and
  answers anything else that does not fit as not found.
- **The interface of the studio** gets a hostname from somebody who is
  about to bind it. It takes the one spelling and nothing else, and a
  refusal says how the name must be written. Nobody is left believing that
  they bound `Example.ORG` when `example.org` is what was stored.

The studio's own hostnames cannot be bound to a site, and neither can any
name under a suffix that the configuration reserves for the platform.

In 0.1.0 only an operator binds hostnames, because nothing yet proves that
a tenant controls a domain.

## Suspension

A tenant is `active` or `suspended`. A suspended tenant can be read by its
members and cannot be changed: every permission that changes something is
refused with its own answer, `tenant-suspended`.

Three things are deliberately unfinished:

- **No operation suspends a tenant in 0.1.0.** The state and its rule
  exist and are tested; the operator's action that sets the state comes
  with the operator's tools.
- **A suspended tenant's site stays public.** The public Worker has no
  database and does not know the state. Whether suspension should take a
  site down, for which reasons, and how fast, is [an open
  decision](../requirements/open-decisions.md). The mechanism would be a
  change that the public Worker can see: of the pointer or of the host
  bindings.
- **A publication that was being activated when its tenant was suspended
  stays unfinished** until the tenant is active again; see
  [publication](publication.md#limits-and-known-gaps-of-010).

## Placement

The registry records where each tenant's data lives. 0.1.0 knows one
placement, `shared`: one D1 database for the data of all tenants.

The default placement for real tenants — the shared database, a database
for each tenant, or a Durable Object for each tenant — is decided before
the first real tenant exists, by an RFC with measurements. The code is
shaped so that the decision changes an adapter and nothing else: the
statements are plain SQLite, the tenant is bound in every one of them, and
no report is written as a query across tenants
([0008](../adr/0008-tenant-data-and-its-placement.md)).

## What tests prove it

| Property | Test |
|---|---|
| A member of one tenant cannot read, change or publish anything of another | The isolation scenarios, with two tenants on every path |
| A stranger cannot tell an existing tenant from a missing one | The interface answers are compared byte for byte, with every address and method |
| A request of a stranger, or of a member without the permission, is refused before its body is read | The interface test records whether the body was read, and it was not |
| One statement decides about a session | The isolation scenarios count the statements of a refusal and of a session |
| No statement crosses tenants or databases | The catalogue tests, and the comparison of a tenant alone with the same tenant among others |
| Every role can do exactly what the table says, and is shown exactly that | The matrix test over every operation |
| A tenant or a binding that stops anywhere is there completely or not at all | The provisioning tests, at every call and in both ways |
| A hostname serves the site that it is bound to, and no other | The isolation and end-to-end scenarios |
| The public Worker cannot reach canonical data | The `policy` and `wasm` gates |

## Limits and known gaps of 0.1.0

- **Creating a principal cannot be repeated safely.** The request has no
  key that makes it the same request when it is sent again: an answer that
  was lost and a request that is repeated make two principals. Principals
  are made by the operator of a development setup today; real sign-in
  replaces this way of making them.
- **Pointers that nothing refers to** can be left by a tenant that was not
  created, as above.
- **Nothing is removed**: no member, no hostname, no site, no tenant. Each
  removal has a design of its own to do, as the section on bindings shows
  for one of them.
- **Lists are cut at 200**, and say so; there is no next part yet.
