# 0020 — A proof of access is bound to the stores that it was read from

**Status.** Accepted

Decided with
[RFC 003](https://github.com/nabbisen/teigdeig/blob/main/rfcs/accepted/003-the-foundation-corrected.md),
which the owner accepted on 2026-12-31. It changes
[0010](0010-authorization.md) and
[0013](0013-crates-and-their-direction.md) in how a proof of access and a
port are kept shut. **It is built, and the unit that built the
sessions is still in review.** Rule 2 was built by unit 003-04: the
stores come out of the ports sealed, and no key exists. Rules 3 to 5
were built by unit 003-05: a session, a tenant's or the operator's,
carries its ports. Two things of that unit are open: the configuration
of the interface still holds the operator, which nothing reads there;
and the value that says whom a request acts for does not carry its
ports yet (rule 7).

## Context

0010 decided that the only way to act on a tenant's data is to hold a
proof of access, and 0013 that a port opens only with a key that the use
cases hold. The design pages said of both: the compiler says so.

The first reading of the foundation by the people who build on it showed
that this holds against code that *uses* the ports and not against code
that *implements* them:

- The key was handed to an implementation with every call, and an
  implementation could use it on the ports that it wrapped. It took the
  bucket out that way.
- A session was a value by itself. `open_session` asked whatever ports
  its caller brought; ports that answered "owner" gave a session that
  was then good for the real ones.
- The operator's proof was made by a public function of the core for
  whoever was named to it twice. Only a search of the sources stood in
  front of it, and the search could be gone around.

No request could do any of this. Code that passed review could, and no
gate would have turned red.

## Decision

1. **A proof of access opens the stores that it was read from, and no
   others.**
2. **The ports hand out a store sealed**, and no key travels. Only the
   crate of the use cases opens a seal. A seal names the ports that made
   it in its type, so what one implementation sealed cannot be handed
   out by another as its own.
3. **A session carries the ports that it was opened on**, and a use case
   takes the session and no ports beside it. Nothing is left that could
   be paired wrongly.
4. **The operator's proof is a session too.** The ports say which
   principal the configuration names, sealed like a store; one function
   compares and makes the session.
5. **The seal, both sessions and both makers live in one module**, and
   nothing else does. Their fields are private to it.
6. **The decision functions of the core stay pure**, and what they
   return opens nothing by itself.
7. **What the compiler does not hold is said, with what holds it
   instead.** Five places are trusted: the crate of the use cases; the
   sign-in, which says whom a request acts for; what implements a store
   or the ports; the entry of a Worker, which owns the bindings; and the
   lints of the workspace, which forbid `unsafe`. Each is held by review
   and by a check of the `policy` gate that fails when the trusted place
   grows: a digest of the module of rule 5, a list of where a session is
   opened, a list of where a port is implemented, the bindings that each
   Worker may name, and that every crate takes the lints. The sign-in is
   held by the compiler too, inside its crate: what says whom a request
   acts for is a value that only the file of the sign-in makes, and it
   carries the ports that were asked, so that the handlers take it and
   no ports beside it. (Added by the review of unit 003-05.)
8. **Each thing that the compiler holds has an example that must not
   compile**, checked for the error that refuses it.

## The trial

A model of rules 2 to 5 was written before the RFC: a crate with the
ports, the seal and the sessions in one module, an adapter, and code
that holds the ports. One attempt of each kind was then added from
outside the module:

| Attempt | Result |
|---|---|
| Open what the ports sealed | `E0624`: the method is private |
| Hand out what other ports sealed as one's own | `E0308`: another type |
| Make a session from its parts | `E0451`: the fields are private |
| Open a session on ports that answer "owner" to everything, and use it | Compiles, and reaches those ports only |

The model had none of the real crates' use cases. Whether every one of
them can take a session and nothing else is shown by building it.

Unit 003-04 built rule 2 in the real crates. The compiler refused the
first two attempts with the codes of the model, for each of the three
stores, and the review's further attempts on the seal — to make one
from its parts, to take it apart, to read its field, to seal a seal
again, to convert it — each with an error of its own.

Unit 003-05 built rules 3 to 5. A native test opens both sessions on
ports of its own making, which say "owner" to everybody, runs every
use case, and finds that the real stores were asked nothing. The
review's attempts to turn such a session to other ports — by naming
them, by a struct update, by taking it apart — were each refused.

## Alternatives

**Keep the key, and forbid by a search that anything but an adapter
implements the ports.** The same door, closed by the weaker tool: the
reading went around six searches of that kind. The search is kept, as
the second net.

**Brand a session with the type of its ports, and keep passing the
ports.** A session of made-up ports could then not be used on the real
ones; but two values would still be passed together, and could be paired
wrongly wherever two ports have one type, as in the tests.

**Check at run time that a session belongs to the ports.** It would be
a check that every use case has to remember, which is what a proof of
access exists to avoid.

## Consequences

- Every use case changes what it takes. The interface, the test kit and
  the Worker follow.
- A session cannot outlive the ports that it was opened on. In a Worker
  that is one request, which is what a session should last.
- A test that wants a session of a second world has to open it there.
- The sentence "the compiler says so" is replaced, wherever it stands,
  by what the compiler holds and what review holds.

## Revisit when

- Real sign-in replaces the development sign-in: the trusted place that
  says whom a request acts for changes its shape then.
- A use case needs to act on two tenants at once, or outside a request.
