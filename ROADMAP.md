# Roadmap

The schedule of teigdeig is a list of milestones in order. It has no
dates: a milestone is finished when its exit criteria are met, and not
before.

The architect proposes the schedule and manages it. The owner authorizes
it. **Everything on this page after the foundation is a proposal that
waits for the owner's authorization.** The rules behind the page — how a
milestone gets its version, what a version means, how a release is made —
are in the book: *Versions and releases* (`docs/src/project/releases.md`)
and decision record 0017.

## Where the project stands

| | |
|---|---|
| **Released** | 0.1.0, *Foundation*, on 2026-12-31. It runs on a developer's machine only and must not be deployed |
| **In work** | Nothing. No milestone is authorized yet |
| **Proposed next** | *The studio's first pages* and *Evidence on the real platform*. They do not depend on each other |
| **Deployed** | Nothing, anywhere |
| **Real tenants** | None |
| **Interfaces promised to stay compatible** | None. The public contract is `v0`: provisional |

## How to read the numbers

- **A milestone is known by its name.** A released milestone has a
  version. A number beside a later milestone, in brackets, is the number
  that the present order would give it: a forecast, which changes when
  the order changes.
- **Series 0 does not end at 0.9.0.** After it come 0.10.0, 0.11.0 and so
  on. A version is three numbers, each compared as a number.
- **1.0.0 is not in the list.** It is not what follows the last
  milestone. It is a decision of the owner; see *The first major version*
  below.

## The milestones

| | Milestone | In one sentence | State | Version |
|---|---|---|---|---|
| 1 | Foundation | One thin path through every layer, real at each step | Released | 0.1.0 |
| 2 | The studio's first pages | A person does in a browser what today only a program can | Proposed | (0.2.0) |
| 3 | Evidence on the real platform | Beliefs about the platform are replaced by measurements, on an account without payment | Proposed | (0.3.0) |
| 4 | Identity and membership | Real people sign in, are invited, and can be removed | Proposed | (0.4.0) |
| 5 | Hostnames and delivery | Every tenant has a name of its own; the public side is fast and cheap | Proposed | (0.5.0) |
| 6 | Content model and workflow | Tenants shape their own kinds of content | Proposed | (0.6.0) |
| 7 | Media | Images and files | Proposed | (0.7.0) |
| 8 | What visitors get | A tenant without a developer has pages that its visitors can read and use | Proposed; depends on D-01 | (0.8.0) |
| 9 | Operations | Limits, export, backups, and everything needed to run it for others | Proposed | (0.9.0) |
| 10 | Hardening | Others try to break it; it is measured at scale; it is audited | Proposed | (0.10.0) |
| | *Not shaped yet* | See *After the named milestones* | — | (0.11.0 and later) |

**What depends on what.**

```text
 Foundation ─┬─► The studio's first pages ──► Identity and membership ─┐
             │                                                         ├─► Operations ─► Hardening
             └─► Evidence on the real platform ─┬─► Hostnames and delivery ─┘
                                                └─► Media ─┐
 D-01 ─► Content model and workflow ───────────────────────┴─► What visitors get
```

*The studio's first pages* and *Evidence on the real platform* can be
built in either order or side by side; whichever is released first is
0.2.0. The order from *Identity and membership* on is the architect's
proposal and depends most on one open decision, D-01: who the first
customer is and what the public gets. A milestone that turns out too
large is split by changing this file, with the owner's word.

The open decisions are in the book, in the chapter *Open decisions*
(`docs/src/requirements/open-decisions.md`).

## Thresholds

Four steps change what the project is answerable for. None of them is a
milestone, and none follows from a milestone being finished. Each is
taken by the owner.

| Threshold | From then on | At the earliest | The owner decides |
|---|---|---|---|
| **The first deployment**, to an account that is not production | The code runs on the platform. Nothing real is on it | As the first step of *Evidence on the real platform* | Which account, and that deployments come from continuous integration only (D-06) |
| **The first real tenant** | Somebody's real content, and data about real people, are in the system | When the conditions below are met | That it happens, for whom, and on which terms (D-17) |
| **A promised interface**: `v0` becomes `v1` | Others may build on it, and a change that breaks them needs a new version of the interface | When the interface has been used enough to be believed | Explicitly, for each interface by itself |
| **The first major version**, 1.0.0 | teigdeig is offered with promises of compatibility | See below | Explicitly, and by name |

**Before the first real tenant**, whatever the version is by then: real
sign-in; an independent review of security and a test of penetration
(Q-SEC-14); an independent audit of accessibility (Q-ACC-6); a restore
from a backup that was rehearsed; export of a tenant's content in a
documented form (G7); the laws that apply are known and answered (D-12);
what happens at every limit of the platform is known and said.

## 1 — Foundation (0.1.0, released)

**Purpose.** Prove the architecture by building one thin path through all
of it — an operator creates a tenant; a member writes and publishes; the
public reads on the tenant's hostname; a release is taken back — with the
boundaries, the tests and the engineering practices that everything later
stands on.

**Built by** the architect. From the next milestone on, the development
team implements from handoffs.

Its RFC, with the evidence for each exit criterion, is
`rfcs/done/001-foundation-and-walking-skeleton.md`.

**Not in it, on purpose.** Real sign-in, pages, media, kinds of content of
a tenant's own, a cache, limits, removal of anything, deployment.

## 2 — The studio's first pages

**Purpose.** A member signs in to the studio in a browser, sees the
tenants they belong to, writes an entry, marks it ready, publishes, looks
at the history and takes a release back. With that come the things that
every later page needs: sessions, protection against forged requests, the
record of who changed what, two languages, and an interface that is
accessible and cannot be misread, checked from the first page.

**Exit criteria**, to be fixed when its RFC is accepted:

1. The journey above can be completed with a keyboard alone, with a
   screen reader, on a narrow screen and enlarged to 400 %, in both
   languages.
2. A session is a cookie that scripts cannot read; it has a limited life,
   is replaced at sign-in, and can be ended. Tests fail without each
   property.
3. Every request that changes something is refused without a valid token
   and without the right origin.
4. Every change leaves a record that the owners of the tenant can read.
5. Every page, in every state that it can be in and in both languages,
   passes the automated checks in a gate. The pass by hand that the
   requirements name is done and recorded, by a person, with the
   assistive technology that the record names.
6. No page needs a script, and none loads anything from elsewhere; the
   content security policy says so.
7. Every text that a person reads comes from the catalogue of messages,
   in words that were reviewed by somebody who reads that language as
   their own.
8. What a person typed is never lost to a time limit, an error or a
   conflict.
9. The end-to-end gate drives the pages.
10. The threat model and the documentation match what was built.

**Still not deployable:** the sign-in stays the one for development.

**Needs.** The owner's acceptance of RFC 002. D-18 (who tries the pages
with assistive technology, and who reviews the Japanese). The languages
(English and Japanese) and the level of accessibility (WCAG 2.2, level
AA) are decided.

## 3 — Evidence on the real platform

**Purpose.** The design rests on facts about the platform that were read
in documentation or observed in a local runtime. This milestone tries
them on a real account that is not production, and measures what nothing
has measured yet: time, processor time and cost. It does so on an account
**without a method of payment**, because the project is not to rest on
paid operation (decision record 0018), and it settles what the design has
to change for that.

**Exit criteria.**

1. Each belief listed as "not validated" on the validation page is
   confirmed or contradicted by a recorded run.
2. The processor time of every kind of request is measured against what
   the free plan allows a request: a public read, each request of the
   studio, and publications from the smallest to the largest. For what
   does not fit, an accepted RFC says how the work is divided.
3. **Where a release is kept** on an account without payment is decided
   by an RFC with measurements. The store that is chosen keeps every
   promise that the design asks of it: the probe was run on the account
   and its report is recorded. Two writes that overlap were produced, and
   one of them was refused.
4. What happens at each daily limit of the free allowances was produced
   on purpose and is documented: what a visitor sees, what a member sees,
   and when it ends. What keeps one sender from using up the allowance of
   a day is designed, in an RFC.
5. The time and the cost of a public request and of a publication are
   measured, from several regions.
6. A hostname under the platform's own domain was taken through its whole
   life on the real platform. A tenant's own domain needs payment
   information at the provider: it is tried only if the owner allows that
   on this account, and is otherwise recorded as not tried.
7. Deployment to the account is repeatable from continuous integration,
   and can be taken back.
8. An RFC about where tenant data lives is ready for decision (D-10).
9. An RFC about caching on the public side is proposed, with a stated
   delay for publications (D-16).
10. No real tenant and no real content is on the account.

**Needs.** D-06 (which account, and a domain for the platform). The
owner's word on decision record 0018.

## 4 — Identity and membership

**Purpose.** Replace the development sign-in by a real one, and complete
what a tenant needs to manage its people.

**Scope.** Signing in and recovery, in a way that does not depend on a
puzzle, on sight or on memory alone; sessions bound to real identities;
invitations; removing a member; handing over ownership; a second factor
for roles with much power; the operator's acts on a tenant — suspend,
reactivate — and access for support that is limited, recorded and
visible.

**Exit criteria**, in outline: the development sign-in cannot be reached
in any build that can be deployed; the design of authentication was
reviewed by somebody who did not write it; every act on access is
recorded.

**Needs.** D-03 (roles), D-04 (how people sign in), D-12 (laws and places).

## 5 — Hostnames and delivery

**Purpose.** Every tenant is reached under a name of its own, safely, and
the public side becomes fast and cheap without ever serving one tenant's
content for another's.

**Scope.** A hostname under the platform's domain for every tenant;
removing and moving a hostname safely; a cache whose keys contain the
tenant and the release; limits on the rate of requests; withdrawing
content in an emergency; what the site of a suspended tenant shows. A
tenant's own domain — proof of control, the states of a certificate — as
a capability that an operator turns on, because the provider asks payment
information for it.

**Needs.** D-05 (kinds of hostname), D-09 (suspension), D-16 (how soon a
publication is seen).

## 6 — Content model and workflow

**Purpose.** Tenants shape their own content.

**Scope.** Kinds of content that a tenant defines; fields of more kinds,
and references; the language and the direction of every piece of content;
content in several languages; what an accessible site needs from content
— a text for every image, structure instead of markup; renaming,
archiving and deleting; a preview; publications of any size; lists in
parts.

**Needs.** D-01 (the first customer and what the public gets), D-15 (one
site or several).

## 7 — Media

**Purpose.** Images and files: uploaded, checked, versioned, referenced
from content, delivered with a release — each image with the text that
stands for it.

**Needs.** The decision of *Evidence on the real platform* about where a
release is kept: files are large, and the stores without payment are
small.

## 8 — What visitors get

**Purpose.** The people who read a tenant's site are the people it is all
for, and teigdeig never meets them. This milestone is about what reaches
them.

**If D-01 says that the platform makes pages** — the architect's
proposal: pages are baked at publication from the tenant's content, with
a presentation that the platform provides and the tenant configures. A
page is a document of a release like any other. **Scope:** presentations
that are accessible as they are; configuration that cannot make them
inaccessible — a colour is checked for contrast when it is chosen; every
page states its language and its direction; no script is needed to read;
nothing of a visitor is recorded. **Exit criteria**, in outline: every
presentation, in every configuration that can be chosen, passes the
automated checks in a gate and a recorded pass by hand.

**If D-01 says structured content only** — the milestone is smaller: the
public contract carries everything that an accessible site needs, and the
documentation shows somebody who builds a site how to use it.

**Needs.** D-01.

## 9 — Operations

**Purpose.** Everything that running the service for others needs.

**Scope.** Measuring what each tenant uses; limits for each tenant, and
what a tenant and its visitors are told at a limit; export; closing a
tenant; backups and a rehearsed restore; removal of objects that nothing
needs; repair of a damaged object; finishing a publication that nobody
repeats; logs, numbers and alerts; pages for operators; runbooks.

**Needs.** D-07 (the commercial model), D-14 (promises).

## 10 — Hardening

**Purpose.** Find out what does not hold, before a tenant does.

**Scope.** A review of security and a test of penetration by somebody
independent; tests under load at the scale that the design assumes; an
independent audit of accessibility, of the studio and of what visitors
get, with people who use assistive technology every day; the
documentation for operators tried by somebody who did not build the
system.

## After the named milestones

Series 0 goes on for as long as the owner has not decided a first major
version: 0.11.0, 0.12.0, and further. What is known to be wanted and has
no milestone yet:

- a review of content by a second person, scheduled publication;
- search;
- keys for programs of a tenant, and calls to a tenant's own systems;
- bringing content in from another system;
- several sites for a tenant (D-15);
- more languages of the studio, and languages written from right to left;
- everything commercial: plans, entitlements, billing, signing up without
  an operator (D-07);
- what a pilot with real tenants teaches, if there is one (D-17).

None of these is promised. Each becomes a milestone when the owner
authorizes it, and gets its place in the order then.

## The first major version

**1.0.0 is not scheduled, and its time is not decided.** It would mean:
teigdeig is offered with promises of compatibility — named interfaces
that stay as they are, and upgrades that lose nothing.

It is made by the owner's explicit decision, which names the version.
Nothing else is that decision: not the authorization of this roadmap or
of any milestone, not the last milestone being finished, not the list
below being met. The form of the decision is in *Versions and releases*.

**Conditions of readiness** — a proposal of the architect. They say when
the question can be put, not how it is answered:

1. The interfaces that are to be promised are named, and each was
   promised by a decision of its own: the public contract, the format of
   an export, and the studio's interface for programs if it is offered to
   tenants.
2. Every release since the first one with data to keep migrates that data
   without loss, and a test shows it. A restore was rehearsed.
3. The independent review of security and the test of penetration are
   done; every finding is closed, or accepted by the owner in writing.
4. The independent audit of accessibility is done; every finding is
   closed or stated. A statement of accessibility is published that says
   what was tested, how, and what does not conform.
5. Real use, or a stated substitute for it: tenants have used teigdeig
   for real content over a period that the owner finds long enough
   (D-17).
6. Somebody who did not build the system has run it from the
   documentation alone (Q-OPS-8).
7. What it costs to run is known from measurements, and the baseline
   without payment holds or its exceptions are stated (0018).
8. The laws that apply are known and answered (D-12).
9. No open decision is left whose answer could break a promise.
10. What series 1 promises about itself is written: which versions are
    corrected, for how long, and how a vulnerability is handled.

## What waits for the owner

1. The authorization of the rules: decision record 0017, *a schedule
   without dates; versions and the release cycle*.
2. The authorization of this roadmap, and of the milestone or milestones
   to begin with.
3. The owner's word on decision record 0018, *the baseline needs no
   payment*, which is the architect's wording of the owner's direction.
4. The acceptance of RFC 002, *the studio's first pages*.
5. The decisions that the next milestones need first: D-18 for *The
   studio's first pages*; D-06 for *Evidence on the real platform*; D-01
   soon, because the order of everything after depends on it.
