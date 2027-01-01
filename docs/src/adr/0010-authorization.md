# 0010 — Permissions, role presets and proofs of access; refuse by default

**Status.** Accepted

**Changed by [0020](0020-proofs-bound-to-their-stores.md)** in rule 4: a
proof of access was a value by itself, and could be had from stores of
somebody's own making. It becomes a session that carries the stores that
it was read from. Decided on 2026-12-31, and built on 2027-01-01 (RFC
003, unit 003-05, which is still in review).

## Context

Every authenticated request acts for a principal, in at most one tenant.
The system must decide whether the request may do what it asks, and it
must be hard to write a handler that forgets to ask.

The materials that the project started from list eight candidate roles and
a matrix, marked provisional. They also separate four things that are
easily mixed up:

- **Roles**: what a person may do in a tenant.
- **Entitlements**: what a tenant's plan includes.
- **Quotas**: how much of it.
- **Policy**: what the platform restricts for safety or for law.

Which roles the product ships is a product decision that has not been
made. The mechanism must not depend on it.

## Decision

1. **Permissions are the stable core.** A permission names one kind of
   action, such as `content.write`. Code asks for permissions and never
   for roles.
2. **A role is a named set of permissions**, defined in one table. The
   first four — owner, editor, publisher, viewer — are provisional. Adding
   or changing a role changes the table and its tests, and no handler.
3. **Refuse by default.** A request is refused unless a rule allows it. An
   unknown principal, a missing membership, an unknown role name and a
   malformed identifier are all refusals.
4. **Access to a tenant is a value.** The only way to open a tenant's data
   is to hold a proof of access, and the only way to obtain one is the
   function that checks the principal, the membership and the state of the
   tenant. The fields of the proof are private to the module that makes
   it. A handler that did not authorize has nothing to open the data with.
   The function is called in one place, on what one statement read from
   the registry at that moment, and never on anything that a caller
   brought along.
5. **A tenant identifier in a request is a claim, not an authority.** It
   chooses which membership is looked up. It never selects data by itself.
6. **No answer tells a stranger that a tenant exists.** "No such tenant"
   and "not your tenant" are the same answer, 404, with the same body,
   found by the same statement. "You are a member, and your role does not
   allow this" is 403, because a member already knows that the tenant
   exists.
7. **Platform operators are not members.** An operator's permissions cover
   the registry: creating tenants, binding hostnames, seeding the first
   owner. They include no permission on content. Access to a tenant's
   content for support, when it comes, is a feature of its own: requested,
   limited in time, and visible to the tenant.
8. **The four axes stay apart.** A role never grants what a plan does not
   include, and paying never grants authority over a tenant. Entitlements,
   quotas and policy get their own checks when they are built; they are
   not expressed as roles.
9. **The state of the tenant is part of the decision.** A suspended tenant
   can be read by its members and cannot be changed.
10. **The permission is asked before the request is looked at, and again
    where the data is opened.** A caller who may not make a request is
    told so, and nothing else: not whether its query, its headers or its
    body were acceptable, and the body is not read. The second question,
    inside the use case, is what makes the first one safe to get wrong.
11. **What a member is shown is what works.** The permissions that the
    interface reports for a session are the ones that its requests will
    be granted at this moment, the state of the tenant included.

## Alternatives

- **Checks on roles in handlers** (`if role == Editor`). Short, and every
  new role means reading every handler.
- **A policy engine or a policy language.** Flexible, and far more than
  four roles need. It can be put behind the same function later if custom
  roles are decided.
- **Row-level security in the database.** SQLite and D1 have none.

## Consequences

- One table says what every role may do, and one test walks every
  operation of the API with every role and compares the answer with the
  table.
- The compiler stops a handler from reaching tenant data without a proof.
  It does not stop a handler from asking for the wrong permission. The
  matrix test does.
- The compiler cannot stop the function of rule 4 from being called in a
  second place by code inside the same crates. A check of the `policy`
  gate does, by reading the sources.
- A session says what was true when it was opened. Sessions live for one
  request, so a change of a role or of a state takes effect with the next
  request.
- Operators cannot read content. Support cases that need it wait for the
  feature of rule 7.

## Revisit when

- The owner decides the roles of the product.
- Custom roles or permissions on single entries are decided. The proof
  then carries more than a role.
