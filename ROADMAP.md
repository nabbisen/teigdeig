# Roadmap

The schedule of teigdeig is a list of milestones in order. It has no
dates: a milestone is finished when its exit criteria are met, and not
before.

The architect proposes the schedule and manages it; the owner decides
it. The owner authorized this roadmap on 2026-12-31: the order of the
milestones, the thresholds, and the first two milestones after the
foundation, by name. **Authorizing the roadmap does not authorize its
milestones**: each of the others is authorized by itself, when it has
exit criteria that can be checked.

The rules behind the page — the states of a milestone, how it gets its
version, what a version means, how a release is made — are in the book:
*Versions and releases* (`docs/src/project/releases.md`) and decision
record 0017.

On this page a *release* is a release of teigdeig, such as 0.1.0. The
unchangeable result of publishing a tenant's site is called a *published
release* here.

## Where the project stands

| | |
|---|---|
| **Released** | 0.1.0, *Foundation*, on 2026-12-31. It runs on a developer's machine only and must not be deployed for use |
| **Authorized, and first** | *The foundation, corrected*: what the development team's reading of the foundation found. Authorized by the owner on 2026-12-31. No unit is started |
| **Authorized** | *The studio's first pages* and *Evidence on the real platform*. They do not depend on each other. Neither has started: each waits for one answer of the owner (below) |
| **In work** | Nothing. The trunk is `0.2.0-dev` |
| **Deployed** | Nothing, anywhere |
| **Real tenants** | None |
| **Interfaces promised to stay compatible** | None. The public contract is `v0`: provisional |

## How to read the numbers

- **A milestone is known by its name** and has no number of its own.
  Only a released milestone has a version. A number in brackets beside
  another milestone is the number that the present order would give it:
  a forecast, which changes when the order changes.
- **Series 0 does not end at 0.9.0.** After it come 0.10.0, 0.11.0 and so
  on. A version is three numbers, each compared as a number.
- **1.0.0 is not in the list.** It is not what follows the last
  milestone. It is a decision of the owner; see *The first major version*
  below.

## The milestones

| Milestone | In one sentence | State | Version |
|---|---|---|---|
| Foundation | One thin path through every layer, real at each step | Released | 0.1.0 |
| The foundation, corrected | Every claim that the first reading found unheld is held by a check that can fail, or is named as a limit | Authorized; it comes first | (0.2.0) |
| The studio's first pages | A person does in a browser what today only a program can | Authorized | (0.3.0) |
| Evidence on the real platform | Beliefs about the platform are replaced by measurements, on an account without payment | Authorized | (0.4.0) |
| Identity and membership | Real people sign in, are invited, and can be removed | Outlined | (0.5.0) |
| Hostnames and delivery | Every tenant has a name of its own; the public side is fast and cheap | Outlined | (0.6.0) |
| Content model and workflow | Tenants shape their own kinds of content | Outlined | (0.7.0) |
| Media | Images and files | Outlined | (0.8.0) |
| What visitors get | A tenant without a developer has pages that its visitors can read and use | Outlined; depends on D-19 | (0.9.0) |
| Operations | Limits, export, backups, and everything needed to run it for others | Outlined | (0.10.0) |
| Hardening | Others try to break it; it is measured at scale; it is audited | Outlined | (0.11.0) |
| *Not shaped yet* | See *After the named milestones* | — | (0.12.0 and later) |

**The states.** *Outlined*: a name, a purpose and a scope; nothing is
built for it. *Authorized*: exit criteria that can be checked, and the
owner's authorization by name. *In work*. *Ready for approval*.
*Released*.

**What depends on what.** An arrow means "is needed by".

```text
 Foundation ─┬─► The studio's first pages ─┬─► Identity and membership ──┐
             │                             │                             ├─► Operations ─┐
             │                             └─► Content model ─┐          │               │
             │                    D-19 ───────► and workflow  │          │               ├─► Hardening
             │                                                ├─► What visitors get ─────┘
             └─► Evidence on the ─┬─► Media ──────────────────┘          │
                 real platform    └─► Hostnames and delivery ────────────┘
```

*The foundation, corrected* is not in the picture: it comes before
everything that the arrows lead to, because each of them is built on
what it corrects. *The studio's first pages* and *Evidence on
the real platform* can then be built in either order or side by side. The order from *Identity and membership* on is the architect's
proposal and depends most on one open decision, D-19: who the first
customer is. What the public gets is decided as a direction (D-01):
structured content always, and pages baked at publication. A milestone that turns out too
large is split by changing this file, with the owner's word.

The open decisions are in the book, in the chapter *Open decisions*
(`docs/src/requirements/open-decisions.md`).

## Thresholds

Four steps change what the project is answerable for. None of them is a
milestone, and none follows from a milestone being finished. Each is
taken by the owner.

| Threshold | From then on | At the earliest | The owner decides |
|---|---|---|---|
| **The first deployment**, for a trial, to an account that is not production | The code runs on the platform, for the length of a measurement. Nothing real is on it, and nobody uses it | As the first step of *Evidence on the real platform* | How is decided (D-06): from continuous integration only, on an account without a method of payment. Which account is open (D-20). Each run needs the owner's approval |
| **The first real tenant** | Somebody's real content, and data about real people, are in the system | When the conditions below are met | That it happens, for whom, and on which terms (D-21). That it *may* happen in series 0, as a pilot, is decided (D-17) |
| **A promised interface**: `v1` is offered beside `v0` | Others may build on it, and a change that breaks them needs a new version of the interface | When the interface has been used enough to be believed | In the owner's own words, which name the interface and `v1`; for each interface by itself |
| **The first major version**, 1.0.0 | teigdeig is offered with promises of compatibility | See below | In the owner's own words, which contain `1.0.0`. No other answer is this decision |

**Before the first real tenant**, whatever the version is by then: real
sign-in; an independent review of security and a test of penetration
(Q-SEC-14); an independent audit of accessibility (Q-ACC-6); a restore
from a backup that was rehearsed; export of a tenant's content in a
documented form (G7); the laws that apply are known and answered (D-12);
what happens at every limit of the platform is known and said; the
provider's terms were read, and allow what the installation does (0018);
who reviews independently is settled (D-22). The owner decided on
2026-12-31 that real tenants may come before a first major version, as a
pilot by invitation (D-17). With the milestones as they stand, a pilot
follows *Operations* and *Hardening*: it is not early.

## Foundation (0.1.0, released)

**Purpose.** Prove the architecture by building one thin path through all
of it — an operator creates a tenant; a member writes and publishes; the
public reads on the tenant's hostname; a published release is taken back — with the
boundaries, the tests and the engineering practices that everything later
stands on.

**Built by** the architect. From the next milestone on, the development
team implements from handoffs.

Its RFC, with the evidence for each exit criterion, is
`rfcs/done/001-foundation-and-walking-skeleton.md`.

**Not in it, on purpose.** Real sign-in, pages, media, kinds of content of
a tenant's own, a cache, limits, removal of anything, deployment.

## The foundation, corrected

**State.** Authorized by the owner on 2026-12-31, to come before *The
studio's first pages*. No unit is started.

**Purpose.** Every claim that the first reading of the foundation found
unheld is held by a check that can fail, or is named as a limit. The
development team read the foundation as the people who have to build on
it, ran it, and tried to break it. No request to the running product
reached another tenant's data or anything unpublished. But some claims
were held by less than the documents said, and would not have been
noticed if they had stopped holding.

**Scope.** In `rfcs/accepted/003-the-foundation-corrected.md`, with what
was found, in seven units:

1. A check for each claim that had none.
2. The `policy` gate guards what it says that it guards.
3. An example that must not compile names its error.
4. What the ports hand out is sealed.
5. A proof of access opens the stores that it was read from, and no
   others.
6. No statement does work in proportion to what a tenant has stored.
7. A pointer that cannot be read ends a publication as failed instead
   of leaving it unfinished; two answers of the interface; the quick
   start no longer prints the development key.

**Why first.** *The studio's first pages* adds a second interface, with
sessions and forms, on these boundaries. And its first unit that makes a
page waits for two names (D-18), so the development team is free now.

**Not in it, and what stays a limit.** The repair of a missing or
unreadable pointer is planned with *Operations*. Five places stay held
by review and a search of the sources, not by the compiler. Both, with
the other limits, are listed in the RFC under *Limits that remain*.

**Exit criteria.** The fourteen acceptance criteria of RFC 003.

## The studio's first pages

**Purpose.** A member signs in to the studio in a browser, sees the
tenants they belong to, writes an entry, marks it ready, publishes, looks
at the history and takes a release back. With that come the things that
every later page needs: sessions, protection against forged requests, the
record of who changed what, two languages, and an interface that is
accessible and cannot be misread, checked from the first page.

**State.** Authorized by the owner on 2026-12-31. Its RFC is accepted:
`rfcs/accepted/002-the-studios-first-pages.md`.

**Exit criteria.** The RFC's acceptance criteria say how each is shown.

1. The journey above can be completed with a keyboard alone, with a
   screen reader, on a narrow screen and enlarged to 400 %, in both
   languages.
2. A session is a cookie that scripts cannot read; it has a limited life
   that the person can lengthen, is replaced at sign-in, and can be
   ended. Tests fail without each property.
3. A request that changes something is carried out only if it has both a
   valid token and the exact origin of the studio. This holds against a
   page of a tenant's site under the same domain. Tests fail without
   each part.
4. Every change leaves a record that the owners of the tenant can read.
5. Every page, in every state that it can be in and in both languages,
   passes the automated checks in a gate. The pass by hand that the
   requirements name is done and recorded, by a person, with the
   assistive technology that the record names.
6. No page needs a script, none loads anything from elsewhere, and none
   can be shown inside another page; the response headers say so, and a
   test reads each.
7. Every text that a person reads comes from the catalogue of messages,
   in words that were reviewed by somebody who reads that language as
   their own.
8. What a person typed is never lost to a time limit, an error, a
   conflict or a second tab.
9. A form that is sent twice does its act once, and a publication
   changes exactly what the page showed.
10. The end-to-end gate drives the pages.
11. The threat model and the documentation match what was built.

**Still not deployable for use:** the sign-in stays the one for
development.

**Waits for.** D-18: who tries the pages with assistive technology, and
who reads the Japanese as their own language. The owner accepted that
both are named before the pages are built: the first unit that makes a
page is not handed over before. Nobody is named yet.

## Evidence on the real platform

**Purpose.** The design rests on facts about the platform that were read
in documentation or observed in a local runtime. This milestone tries
them on a real account that is not production, and measures what nothing
has measured yet: time, processor time and cost. It does so on an account
**without a method of payment**, because the project is not to rest on
paid operation (decision record 0018), and it settles what the design has
to change for that.

**Exit criteria.**

1. Each belief listed as "not validated" on the validation page is
   confirmed or contradicted by a recorded run — except those about
   something that needs payment: the object store, a tenant's own
   domain, a price as billed. Each of those is recorded as not tried,
   by name, unless the owner allowed its trial.
2. The processor time of every kind of request is measured against what
   the free plan allows a request: a public read, each request of the
   studio, and publications from the smallest to the largest. For what
   does not fit, an accepted RFC says how the work is divided.
3. **Where a published release is kept** on an account without payment is
   decided by an RFC with measurements. The RFC answers what happens to
   the two rules that the choice touches: which stores the public Worker
   has, and who checks the digest of what is written. The store that is chosen keeps every
   promise that the design asks of it: the probe was run on the account
   and its report is recorded. Two writes that overlap were produced, and
   one of them was refused.
4. What happens at each daily limit of the free allowances was produced
   on purpose and is documented: what a visitor sees, what a member sees,
   and when it ends. The protections that the provider gives without
   payment are set up and tried, and what they stop and do not stop is
   recorded: the baseline does not promise to stay up against somebody
   who means to stop it (decision record 0018), and the record says how
   far it is from that.
5. The time of a public request and of a publication is measured from
   at least two places on different continents, which the record names.
   What they would cost on a paid plan is given as arithmetic from the
   measured counts and the list prices.
6. A hostname under the platform's own domain was taken through its whole
   life on the real platform. A tenant's own domain needs payment
   information at the provider: it is tried only if the owner allows that
   on this account, and is otherwise recorded as not tried.
7. Deployment to the account is repeatable from continuous integration,
   and can be taken back.
8. An RFC about where tenant data lives is ready for decision (D-10).
9. An RFC about caching on the public side is proposed, with a stated
   delay for publications (D-16).
10. No real tenant and no real content is on the account. The studio,
    whose only sign-in is the one for development, is reachable there
    only for the length of a run, with a key that was made for that run:
    the milestone's RFC says exactly how, and a test shows that it
    answers nobody outside a run.

**State.** Authorized by the owner on 2026-12-31. Its RFC is not written
yet.

**How** is decided (D-06). The milestone's RFC carries it out, and has to
answer what an independent reading of that decision found missing:

- Running the studio and the probe on a real account changes a rule of
  the development sign-in (decision record 0014) and a sentence of the
  threat model. It is an amendment at a security boundary, and the RFC
  needs the owner's acceptance for it.
- A Worker gets a public name of its own by default. It is switched off,
  with the addresses of previews, and a test shows it.
- The key of a run is made in the run, never appears in a log, and
  carries an end that the Worker enforces: a run that dies leaves nothing
  open.
- The deployment is a workflow of its own, not the one that runs for
  pull requests. Its secret lives in a protected environment: only the
  trunk deploys, each run needs the owner's approval, and nobody can go
  around that.
- What the token may do, and when it ends. A run ends by listing what is
  left on the account.

**Waits for.** D-20: which account, and which domain or none.

## Identity and membership

**Purpose.** Replace the development sign-in by a real one, and complete
what a tenant needs to manage its people.

**Scope.** Signing in and recovery, in a way that does not depend on a
puzzle, on sight or on memory alone; sessions bound to real identities;
invitations; removing a member; handing over ownership; a second factor
for roles with much power; the operator's acts on a tenant — suspend,
reactivate — and access for support that is limited, recorded and
visible.

**Exit criteria**, in outline — they are fixed when the milestone is
authorized, as for every outlined milestone below: the development sign-in cannot be reached
in any build that can be deployed; the design of authentication was
reviewed by somebody who did not write it; every act on access is
recorded.

**Needs.** D-03 (roles), D-04 (how people sign in), D-12 (laws and places).

## Hostnames and delivery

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

Also here: whether the studio lives under another domain than the
tenants' sites. Under one domain, a browser treats them as one site.

**Needs.** D-05 (kinds of hostname), D-09 (suspension), D-16 (how soon a
publication is seen).

## Content model and workflow

**Purpose.** Tenants shape their own content.

**Scope.** Kinds of content that a tenant defines; fields of more kinds,
and references; the language and the direction of every piece of content;
content in several languages; what an accessible site needs from content
— a text for every image, structure instead of markup; renaming,
archiving and deleting; a preview; publications of any size; lists in
parts.

**Needs.** D-19 (the first customer), D-15 (one
site or several).

## Media

**Purpose.** Images and files: uploaded, checked, versioned, referenced
from content, delivered with a release — each image with the text that
stands for it.

It decides whether media is part of the baseline without payment or a
capability that an operator turns on: files are large, and the stores
without payment are small.

**Needs.** The decision of *Evidence on the real platform* about where a
published release is kept.

## What visitors get

**Purpose.** The people who read a tenant's site are the people it is all
for, and teigdeig never meets them. This milestone is about what reaches
them.

**The direction is decided** (D-01, 2026-12-31): pages are baked at
publication from the tenant's content, with a presentation that the
platform provides and the tenant configures; nothing is rendered when a
visitor asks; and structured
content stays available to those who build a site themselves. A page is
a document of a published release like any other. The design is an RFC,
and it is confirmed with candidate tenants first (D-19). **Scope:** presentations
that are accessible as they are; configuration that cannot make them
inaccessible — a colour is checked for contrast when it is chosen; every
page states its language and its direction; no script is needed to read;
nothing of a visitor is recorded. **Exit criteria**, in outline: every
presentation, in every configuration that can be chosen, passes the
automated checks in a gate and a recorded pass by hand.

**For those who build a site themselves**: the public contract carries
everything that an accessible site needs, and the documentation shows how
to use it.

**Known to follow from the direction**, and left for the RFC: a corrected
presentation reaches a site only with its next publication, because a
published release never changes; a change of configuration bakes every
page again, inside the limits of a publication; and the addresses of
pages become something that visitors link to.

**Needs.** D-19; and whether the level of accessibility that was decided
for the studio is also the level for these pages.

## Operations

**Purpose.** Everything that running the service for others needs.

**Scope.** Measuring what each tenant uses; limits for each tenant, and
what a tenant and its visitors are told at a limit; export; closing a
tenant; backups and a rehearsed restore; removal of objects that nothing
needs; repair of a damaged object; finishing a publication that nobody
repeats; logs, numbers and alerts; pages for operators; runbooks.

**Needs.** D-07 (the commercial model), D-14 (promises).

## Hardening

**Purpose.** Find out what does not hold, before a tenant does.

**Scope.** A review of security and a test of penetration by somebody
independent; tests under load at the scale that the design assumes; an
independent audit of accessibility, of the studio and of what visitors
get, with people who use assistive technology every day; the
documentation for operators tried by somebody who did not build the
system.

## After the named milestones

Series 0 goes on for as long as the owner has not decided a first major
version: 0.12.0, 0.13.0, and further. What is known to be wanted and has
no milestone yet:

- a review of content by a second person, scheduled publication;
- search;
- keys for programs of a tenant, and calls to a tenant's own systems;
- bringing content in from another system;
- several sites for a tenant (D-15);
- more languages of the studio, and languages written from right to left;
- everything commercial: plans, entitlements, billing, signing up without
  an operator (D-07);
- what a pilot with real tenants teaches, if there is one (D-21).

None of these is promised. Each becomes a milestone when the owner
authorizes it, and gets its place in the order then.

## The first major version

**1.0.0 is not scheduled, and its time is not decided.** It would mean:
teigdeig is offered with promises of compatibility — named interfaces
that stay as they are, and upgrades that lose nothing.

It is made by the owner's explicit decision, in the owner's own words,
and those words contain `1.0.0`. Nothing else is that decision: not
"yes" or "authorized" in answer to anything, not the authorization of
this roadmap or of any milestone, not the last milestone being finished,
not the list below being met. The decision opens series 1; the release
1.0.0 is then prepared and approved like every release. The form is in
*Versions and releases*.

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
   (D-21).
6. Somebody who did not build the system has run it from the
   documentation alone (Q-OPS-8).
7. What it costs to run on a paid plan is known from a bill, not only
   from arithmetic; and the baseline without payment holds, with what it
   does not promise stated (0018).
8. The laws that apply are known and answered (D-12).
9. No open decision is left whose answer could break a promise.
10. What series 1 promises about itself is written: which versions are
    corrected, for how long, and how a vulnerability is handled.

## What waits for the owner

Nothing waits to be authorized. Each unit of *The foundation, corrected*
starts when the owner hands it over.

The owner's answers that are open, and what each holds:

1. **D-18**, for *The studio's first pages*: two names — who makes the
   pass by hand, and who reads the Japanese as their own language. The
   rule is accepted; nobody is named.
2. **D-20**, for *Evidence on the real platform*: which account, and
   which domain or none.
3. **D-19**, before *Content model and workflow*: the first customer —
   candidate tenants, or who speaks with them.
4. **D-22**, before *Hardening*: who reviews independently, and what it
   may cost.
5. **D-21**, when its conditions are met: the first real tenant.
