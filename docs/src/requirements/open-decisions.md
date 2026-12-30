# Open decisions

What is not decided, who decides it, and which work waits for it.

A decision is listed here when the answer cannot be found by building or
by measuring alone: it depends on what the business wants, on money, on
law, or on a risk that the owner has to accept. Technical choices that the
architect can make and defend are in [the decision
records](../adr/index.md) instead.

Nothing that is built forecloses any option below. Where the code needed
*some* answer, it took the smallest one, and the entry says which.

## Overview

"Needed before" names the milestone of [the roadmap](../project/roadmap.md)
whose design cannot be finished without the answer.

| # | Decision | Needed before | The architect recommends |
|---|---|---|---|
| D-01 | The first customer, and what the public gets | *Content model and workflow* | Structured content, and pages baked at publication from presentations that the platform makes; confirm with a few candidate tenants first |
| D-02 | The languages of the studio | *The studio's first pages* | Two from the first page: English and Japanese |
| D-03 | Roles, and the steps before publication | *Identity and membership* | Keep few roles on stable permissions; no step of review at first |
| D-04 | How people sign in | *Identity and membership* | No passwords of our own; an RFC compares the rest |
| D-05 | Which kinds of hostname | *Hostnames and delivery* | A name under the platform's domain for everybody, and a subdomain of the tenant's own |
| D-06 | The platform's own domain, and an account that is not production | *Evidence on the real platform* | A separate account, reached only from continuous integration. Which plan it needs is being examined again |
| D-07 | The commercial model | *Operations* | Build limits as a mechanism of their own; decide plans later, as data |
| D-08 | Contributions from outside | The first contribution | Decide before inviting any |
| D-09 | What the site of a suspended tenant shows | *Hostnames and delivery* | It depends on the reason: taken down at once for security, never silently for money |
| D-10 | Where the data of a tenant lives | The first real tenant | Decide by an RFC with measurements |
| D-12 | Which laws apply, and where data may be | *Identity and membership* | Name the first jurisdictions; until then keep no personal data beyond a name |
| D-13 | The level of accessibility | *The studio's first pages* | WCAG 2.2, level AA |
| D-14 | Promises of availability and support | The first paying tenant | None before measurements exist |
| D-15 | One site for a tenant, or several | *Content model and workflow* | One, unless D-01 says otherwise |
| D-16 | How soon a publication must be seen everywhere | *Hostnames and delivery* | Within a stated, short time; at once for an emergency withdrawal |

Two things wait for the owner's word that are not questions but
proposals: [the schedule and the versions](../adr/0017-schedule-and-versions.md),
and [the roadmap](../project/roadmap.md) with its milestones.

## D-01 — The first customer, and what the public gets

**The question.** For whom is teigdeig built first, and what is the thing
they get: structured content that a program reads, web pages that a person
reads, or both?

**Why it matters.** It decides the content model, whether the platform
renders pages at all, how much presentation a tenant can shape, which
kinds of media matter, and whether search, private delivery or several
sites are in scope. The starting documents name seven kinds of customer
and four ways to position the product, and choose none.

**What is built.** Published content is JSON documents under a provisional
contract. The release format does not care what a document is: a page is
another document with another type.

**Options.**

1. *Structured content only.* The tenant, or somebody working for the
   tenant, builds whatever shows it. Mostly built. It needs a developer on
   the tenant's side.
2. *Pages too, baked at publication.* A publication renders pages from the
   tenant's content with a presentation that the platform provides and the
   tenant configures. A page is then a document of a release like any
   other: immutable, verified, taken back with its release. No rendering
   happens when a visitor asks.
3. *Pages rendered when a visitor asks.* More flexible, and it puts
   computation and failure on the public path.

**Recommendation.** Option 2 as the direction, built after the content
model, with option 1 always available. It fits the idea — content is
*baked* — and it serves tenants who have no developer, which is what the
working assumption about the users says. It is also the largest single
piece of work on the way to a first major version, which is why it should
be confirmed with a handful of candidate tenants before it is designed.
Option 3 is not recommended: it gives up what makes the public side
simple.

## D-02 — The languages of the studio

**The question.** Which languages does the studio speak?

**Why it matters.** Every text of every page comes from a catalogue from
the first page on. Adding a language later is cheap only if the mechanism
was real from the start, which takes two languages.

**Recommendation.** English and Japanese. The starting documents name
Japan and the Asia-Pacific region first among the places to measure from;
and a second language with another script, another order of names and
other conventions for dates tests the mechanism harder than a second
European language would. Which languages *content* can be in is a separate
matter, and not limited by this.

## D-03 — Roles, and the steps before publication

**The question.** Which roles does a tenant get, and is there a step
between writing and publishing: a review, an approval, a schedule?

**What is built.** Eight permissions, and four provisional roles made of
them: owner, editor, publisher, viewer. Three separate acts: save, mark
ready, publish. Code asks for permissions, never for roles, so the roles
can change without touching the checks
([0010](../adr/0010-authorization.md)).

**Options.** Keep the four; add an administrator who manages members and
hostnames without being an owner; adopt the larger catalogue of the
starting documents, which adds a schema manager, a reviewer, a developer
and an auditor; let tenants define roles of their own.

**Recommendation.** Few roles. Add the administrator when there is
something to administer. No step of review at first: marking ready and
publishing already need different permissions, so a tenant that wants two
people to agree can have that today by giving the two permissions to
different people. A formal review with comments is a feature to add when a
tenant asks for it. Roles of a tenant's own: not before a first major
version.

## D-04 — How people sign in

**The question.** With what does a person prove who they are?

**Why it matters.** It is the security of everything, the first personal
data that the platform keeps, and possibly a dependency on another
company.

**Options.** Passwords with a second factor, kept by teigdeig; passkeys;
links sent by e-mail; signing in with an account elsewhere (OpenID
Connect); an access service of the platform's provider in front of the
studio. They can be combined.

**Recommendation.** Do not keep passwords. Beyond that, the choice needs a
comparison that has not been made: an RFC before *Identity and
membership*. What the owner's answer has to settle first: may signing in
depend on an account at another company, and may the platform send e-mail?

## D-05 — Which kinds of hostname

**The question.** Under which names can a tenant's site be reached?

**Options.**

1. A name under a domain of the platform, for every tenant.
2. A subdomain of the tenant's own domain, such as `www.example.org`.
3. The apex of the tenant's domain, such as `example.org`.

**What is known.** According to the provider's documentation, 100 custom
hostnames are included and each further one costs 0.10 USD a month, and
serving the apex of a customer's domain needs a plan for enterprises. None
of this has been tried ([validation](../design/validation.md)).

**Recommendation.** Options 1 and 2. Option 3 when a paying need for it
exists, or when the trial on the real platform shows a way that does not
need the larger plan.

## D-06 — The platform's own domain, and an account that is not production

**The question.** Under which domain does the platform itself live — the
studio, and the names of option 1 above — and on which account can it be
tried?

**Why it matters.** Everything on the [validation
page](../design/validation.md) under "not validated" waits for an account.
So does every number about speed and cost.

**Recommendation.** An account that is used for nothing else. Deployments
to it happen only from continuous integration, on a manual start, with a
token that can do nothing outside that account. Nobody deploys from a
desk, and no agent of the project holds a credential.

**Which plan.** The architect first recommended the platform's smallest
paid plan, on the ground that the studio needs it. The owner does not
want the project to rest on paid operation, and asked whether it must.
The ground did not hold as it was stated
([validation](../design/validation.md#read-in-the-documentation)): the
calls of a publication fit the free plan, and its processor time has not
been measured. What the platform asks money or a method of payment for,
part by part, is being examined, and the recommendation follows from
that.

## D-07 — The commercial model

**The question.** What does a tenant pay for, what is included, and who can
create a tenant?

**Why it can wait.** Nothing that is planned before *Operations* depends on
a price.

**What should not wait.** Two principles that the design already follows
([business rules](../product/business-rules.md), B3 and B13): who pays is
not who owns, and a plan is never a permission.

**Recommendation.** Build limits for each tenant as a mechanism of their
own — what is counted, over which time, what happens at the limit — and
keep plans as data on top of it. Decide the plans when there are
measurements of cost and conversations with customers. Decide separately,
and earlier, whether anybody can create a tenant for themselves: it changes
what signing up must defend against.

## D-08 — Contributions from outside

**The question.** Does the project accept changes from people outside the
team, and under which terms?

**What is given.** The licence: Apache-2.0.

**What is built.** `CONTRIBUTING.md` says that the policy is being decided
and asks to open an issue before investing work in a change.

**Recommendation.** Decide before inviting contributions: whether they are
wanted at this stage, and whether a contributor confirms the origin of
their work by a sign-off in each commit or by an agreement.

## D-09 — What the site of a suspended tenant shows

**The question.** When a tenant is suspended, does its public site stay?

**What is built.** It stays. The public side has no database and does not
know the state of a tenant ([tenancy](../design/tenancy.md)).

**Recommendation.** It depends on the reason, and the two reasons should
be two different states
([business rules](../product/business-rules.md), B31 and B32):

- *for security or by law*: the site is withdrawn at once, by an operator,
  with a record;
- *for money*: the site stays, the studio becomes read-only, and what
  follows after a stated period of grace is told to the tenant beforehand.

The mechanism for the first is the same as for an emergency withdrawal of
content, and is designed with it.

## D-10 — Where the data of a tenant lives

**The question.** One shared database for all tenants, a database for each
tenant, or a Durable Object with its own storage for each tenant?

**What is built.** One shared database, and a schema and statements that
are the same for every answer
([0008](../adr/0008-tenant-data-and-its-placement.md)).

**Why it is the owner's too.** The answers differ in cost, in how strong
the separation between tenants is, and in how a single tenant is restored
or moved.

**Recommendation.** Decide by an RFC with measurements from the real
platform, before the first real tenant exists. The record expects the
Durable Object for each tenant to be the answer, and says what would
change that.

## D-12 — Which laws apply, and where data may be

**The question.** In which countries are the first tenants and their
readers, which personal data does the platform keep about whom, and may
that data be anywhere?

**Why it matters.** The first real sign-in brings the first personal data
that identifies somebody. From then on there are obligations: to say what
is kept and for how long, to delete it, to name the companies that process
it.

**What is built.** A display name for each principal, and nothing else.
No claim about compliance or about where data is kept is made anywhere.

**Recommendation.** Name the first jurisdictions and take advice for them
before *Identity and membership* is designed.

## D-13 — The level of accessibility

**The question.** Against which standard is the studio verified?

**Recommendation.** WCAG 2.2, level AA, as the starting documents propose:
verified by automated checks in the gates and by use with a keyboard and a
screen reader, from the first page, and audited independently before the
first real tenant. The requirements already assume it
([quality](quality.md#accessibility)).

## D-14 — Promises of availability and support

**The question.** What does the service promise about being available, and
about answering when something is wrong?

**Recommendation.** Nothing until there are measurements and people to
keep the promise. A promise is then a decision about cost.

## D-15 — One site for a tenant, or several

**The question.** Can a tenant have more than one site?

**What is built.** The model has sites, and every address of the studio
names one. A tenant gets exactly one, and it can have several hostnames.

**Recommendation.** One, until D-01 says that tenants with several sites —
an agency, an organisation with several publications — are the first
customers.

## D-16 — How soon a publication must be seen everywhere

**The question.** After a member publishes, how long may it take until
every visitor sees it?

**What is built.** No time at all: nothing is cached, so the next request
sees the new release. The price is on [the delivery
page](../design/delivery.md#what-a-request-costs).

**Why it is a decision.** A cache makes the public side faster and much
cheaper, and it means that for a short time some visitors see the release
before. How long that may be is a promise to tenants.

**Recommendation.** A short, stated time — to be chosen with measurements
— for ordinary publications, and a separate path that takes effect at once
for withdrawing something in an emergency.

## How a decision is taken

The owner answers. The architect records the answer — as a decision record
when it shapes the architecture, as a change of the requirements
otherwise — and the entry moves from this page to the table below. A
number is never given to another decision.

## Decided

| # | Decision | The owner's answer | When | Where it lives now |
|---|---|---|---|---|
| D-11 | Licences that dependencies may have | The five that the `deny` gate allows: Apache-2.0, MIT, BSD-3-Clause, Unicode-3.0 and Zlib. Another licence needs the owner's word | 2026-12-31, with the release of 0.1.0 | `deny.toml`; [how the project works](../project/process.md#what-needs-whose-word) |

**About D-11.** The first two licences cover almost everything.
BSD-3-Clause and Zlib were each needed for one crate, and Unicode-3.0 for
the tables of Unicode that several crates carry. All five are permissive
and compatible with the project's own licence, Apache-2.0. One dependency
that is reported as unmaintained is accepted with a written reason in
`deny.toml`. Still to do: a notice of third-party licences, before
anything is distributed in built form.

What the architect decided — the language, the shape of the system, how a
release is made and served — is in [the decision records](../adr/index.md),
each with its reasons, its alternatives, and what would make it worth
another look. Those decisions stand unless the owner says otherwise.
