# Roadmap

The schedule of teigdeig is a list of milestones in order. It has no
dates: a milestone is finished when its exit criteria are met, and not
before. Each milestone is one release, and its number is its version.

The architect proposes the schedule and manages it. The owner authorizes
it. **Every milestone after 0.1.0 is a proposal that waits for the owner's
authorization.**

## Where the project stands

**0.1.0, the foundation, is built and is a candidate for release.** It
waits for the owner's review and approval. Its RFC is
`rfcs/accepted/001-foundation-and-walking-skeleton.md`, with the evidence
for each of its criteria.

Version 0.1.0 must not be deployed: it has a sign-in for development only.

## The milestones

| Version | Milestone | In one sentence | State |
|---|---|---|---|
| 0.1.0 | Foundation | One thin path through every layer, real at each step | Candidate |
| 0.2.0 | The studio's first pages | A person does in a browser what today only a program can | Proposed |
| 0.3.0 | Evidence on the real platform | Beliefs about the platform are replaced by measurements | Proposed |
| 0.4.0 | Identity and membership | Real people sign in, are invited, and can be removed | Proposed |
| 0.5.0 | Hostnames and delivery | A tenant brings its own domain; the public side is fast and cheap | Proposed |
| 0.6.0 | Content model and workflow | Tenants shape their own kinds of content, and what the public gets | Proposed |
| 0.7.0 | Media | Images and files | Proposed |
| 0.8.0 | Operations | Limits, export, backups, and everything needed to run it for others | Proposed |
| 0.9.0 | Hardening | Others try to break it; it is measured at scale | Proposed |
| 1.0.0 | — | The first version for real tenants | The owner's decision |

**About the order.** 0.2.0 and 0.3.0 do not depend on each other; 0.3.0
can begin as soon as an account exists to try things on. The order from
0.4.0 on is the architect's proposal and depends most on one open decision,
D-01: who the first customer is and what the public gets. A milestone that
turns out too large is split by changing this file, with the owner's word.

The open decisions, D-01 to D-16, are in the book, in the chapter *Open
decisions* (`docs/src/requirements/open-decisions.md`).

## 0.1.0 — Foundation

**Purpose.** Prove the architecture by building one thin path through all
of it — an operator creates a tenant; a member writes and publishes; the
public reads on the tenant's hostname; a release is taken back — with the
boundaries, the tests and the engineering practices that everything later
stands on.

**Built by** the architect. From 0.2.0 on, the development team implements
from handoffs.

**Exit criteria.**

1. The whole path works in the local runtime, end to end, as a gate.
2. Isolation between tenants is tested with two tenants on every path that
   exists.
3. A publication that stops at any call changes nothing or everything, and
   repeating it finishes it exactly once.
4. The public Worker cannot reach unpublished data, and a gate checks its
   configuration, its dependencies and its built module.
5. All eight gates pass, on a developer's machine and in continuous
   integration.
6. The requirements, the design, the decisions and what is undecided are
   written, and the book builds with its links checked.
7. The foundation was reviewed for security, the findings are recorded,
   and the threat model is written.
8. The owner has reviewed the foundation and approved the release.

**Not in it, on purpose.** Real sign-in, pages, media, kinds of content of
a tenant's own, a cache, limits, removal of anything, deployment.

## 0.2.0 — The studio's first pages

**Purpose.** A member signs in to the studio in a browser, sees the
tenants they belong to, writes an entry, marks it ready, publishes, looks
at the history and takes a release back. With that come the things that
every later page needs: sessions, protection against forged requests, the
record of who changed what, two languages, and accessibility that is
tested from the first page.

**Exit criteria**, to be fixed when its RFC is accepted:

1. The journey above can be completed with a keyboard alone, in both
   languages.
2. A session is a cookie that scripts cannot read; it has a limited life,
   is replaced at sign-in, and can be ended. Tests fail without each
   property.
3. Every request that changes something is refused without a valid token
   and without the right origin.
4. Every change leaves a record that the owners of the tenant can read.
5. Every page passes the automated accessibility checks in a gate, and a
   pass with a screen reader is recorded.
6. No page loads a script from elsewhere, and the content security policy
   says so.
7. Every text that a person reads comes from the catalogue of messages,
   and a gate refuses one that does not.
8. The end-to-end gate drives the pages.
9. The threat model and the documentation match what was built.

**Still not deployable:** the sign-in stays the one for development.

**Needs.** D-02 (languages), D-13 (level of accessibility).

## 0.3.0 — Evidence on the real platform

**Purpose.** The design rests on facts about the platform that were read
in documentation or observed in a local runtime. This milestone tries them
on a real account that is not production, and measures what nothing has
measured yet: time, processor time and cost.

**Exit criteria.**

1. Each belief listed as "not validated" on the validation page is
   confirmed or contradicted by a recorded run.
2. The probe was run on the account: the adapters keep there every
   promise of their ports that they keep in the local runtime, or the
   difference is recorded and the design answers it. Two writes that
   overlap were produced, and one of them was refused.
3. The time and the cost of a public request and of a publication are
   measured, from several regions, the largest allowed publication
   included.
4. A custom hostname was taken through its whole life on the real
   platform.
5. Deployment to the account is repeatable from continuous integration,
   and can be taken back.
6. An RFC about where tenant data lives is ready for decision (D-10).
7. An RFC about caching on the public side is proposed, with a stated
   delay for publications (D-16).
8. No real tenant and no real content is on the account.

**Needs.** D-06 (an account and a domain).

## 0.4.0 — Identity and membership

**Purpose.** Replace the development sign-in by a real one, and complete
what a tenant needs to manage its people.

**Scope.** Signing in and recovery; sessions bound to real identities;
invitations; removing a member; handing over ownership; a second factor
for roles with much power; the operator's acts on a tenant — suspend,
reactivate — and access for support that is limited, recorded and visible.

**Exit criteria**, in outline: the development sign-in cannot be reached
in any build that can be deployed; the design of authentication was
reviewed by somebody who did not write it; every act on access is
recorded.

**Needs.** D-03 (roles), D-04 (how people sign in), D-12 (laws and places).

## 0.5.0 — Hostnames and delivery

**Purpose.** A tenant brings its own domain safely, and the public side
becomes fast and cheap without ever serving one tenant's content for
another's.

**Scope.** Proof of control of a domain; the states of a certificate;
removing and moving a hostname safely; a hostname under the platform's
domain for every tenant; a cache whose keys contain the tenant and the
release; limits on the rate of requests; withdrawing content in an
emergency; what the site of a suspended tenant shows.

**Needs.** D-05 (kinds of hostname), D-09 (suspension), D-16 (how soon a
publication is seen).

## 0.6.0 — Content model and workflow

**Purpose.** Tenants shape their own content, and the public gets what the
product is for.

**Scope.** Kinds of content that a tenant defines; fields of more kinds,
and references; content in several languages; renaming, archiving and
deleting; a preview; publications of any size; lists in parts; and the
public output that D-01 decides — in the architect's proposal: pages,
baked at publication.

**Needs.** D-01 (the first customer and what the public gets), D-15 (one
site or several).

## 0.7.0 — Media

**Purpose.** Images and files: uploaded directly to storage, checked,
versioned, referenced from content, delivered with a release.

## 0.8.0 — Operations

**Purpose.** Everything that running the service for others needs.

**Scope.** Measuring what each tenant uses; limits for each tenant;
export; closing a tenant; backups and a rehearsed restore; removal of
objects that nothing needs; repair of a damaged object; finishing a
publication that nobody repeats; logs, numbers and alerts; pages for
operators; runbooks.

**Needs.** D-07 (the commercial model), D-14 (promises).

## 0.9.0 — Hardening

**Purpose.** Find out what does not hold, before a tenant does.

**Scope.** A review of security and a test of penetration by somebody
independent; tests under load at the scale that the design assumes; an
independent audit of accessibility; the documentation for operators tried
by somebody who did not build the system.

## 1.0.0

The first version that is offered to real tenants. When, and what is
promised to stay compatible from then on — the public contract, the format
of an export — is decided by the owner beforehand.

## What waits for the owner

1. The review of the foundation and the approval of the release of 0.1.0.
2. The authorization of this roadmap and of milestone 0.2.0.
3. The decisions that the next milestones need first: D-02 and D-13 for
   0.2.0; D-06 for 0.3.0; D-11 for the release of 0.1.0.
