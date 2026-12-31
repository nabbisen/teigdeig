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
| D-03 | Roles, and the steps before publication | *Identity and membership* | Keep few roles on stable permissions; no step of review at first |
| D-04 | How people sign in | *Identity and membership* | No passwords of our own; an RFC compares the rest |
| D-05 | Which kinds of hostname | *Hostnames and delivery* | A name under the platform's domain for everybody, and a subdomain of the tenant's own |
| D-07 | The commercial model | *Operations* | Build limits as a mechanism of their own; decide plans later, as data |
| D-08 | Contributions from outside | The first contribution | Decide before inviting any |
| D-09 | What the site of a suspended tenant shows | *Hostnames and delivery* | It depends on the reason: taken down at once for security, never silently for money |
| D-10 | Where the data of a tenant lives | The first real tenant | Decide by an RFC with measurements |
| D-12 | Which laws apply, and where data may be | *Identity and membership* | Name the first jurisdictions; until then keep no personal data beyond a name |
| D-14 | Promises of availability and support | The first paying tenant | None before measurements exist |
| D-15 | One site for a tenant, or several | *Content model and workflow* | One, unless D-19 says otherwise |
| D-16 | How soon a publication must be seen everywhere | *Hostnames and delivery* | Within a stated, short time; at once for an emergency withdrawal |
| D-18 | Who tries the pages with assistive technology, and who reads the Japanese as their own language. **The rule is accepted; nobody is named** | The first Japanese sentence; the end of *The studio's first pages* | The owner names a person for each |
| D-19 | The first customer | *Content model and workflow* | The owner names candidate tenants, or who speaks with them; the architect supplies the questions |
| D-20 | The account and the domain for the trials | *Evidence on the real platform* | An account without a method of payment or a subscription; a domain that is used for nothing else, or none yet |
| D-21 | The first real tenant: that it happens, for whom, on which terms, on which installation | The first real tenant | Not before *Operations* and *Hardening* |
| D-22 | Who reviews independently — security, penetration, accessibility — and what it may cost | *Hardening* | Decide before *Operations* ends |

The numbers D-01, D-02, D-06, D-11, D-13 and D-17 are [decided](#decided).
Three of them were decided as a rule or a direction, and what each left
open has a number of its own: D-19, D-20 and D-21.

The owner authorized [the schedule and the versions](../adr/0017-schedule-and-versions.md),
[the roadmap](../project/roadmap.md) with its first two milestones, [the
baseline without payment](../adr/0018-the-baseline-needs-no-payment.md)
and RFC 002 on 2026-12-31.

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
of this has been tried ([validation](../design/validation.md)). Turning
custom hostnames on asks for payment information at the provider; a name
under the platform's own domain does not ([the platform's
plans](../design/platform-plans.md#names)).

**Recommendation.** Option 1 for every tenant, as the baseline that needs
no payment ([0018](../adr/0018-the-baseline-needs-no-payment.md)). Option
2 as a capability that an operator turns on. Option 3 when a paying need
for it exists, or when the trial on the real platform shows a way that does not
need the larger plan.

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

## D-14 — Promises of availability and support

**The question.** What does the service promise about being available, and
about answering when something is wrong?

**Recommendation.** Nothing until there are measurements and people to
keep the promise. A promise is then a decision about cost.

## D-15 — One site for a tenant, or several

**The question.** Can a tenant have more than one site?

**What is built.** The model has sites, and every address of the studio
names one. A tenant gets exactly one, and it can have several hostnames.

**Recommendation.** One, until D-19 says that tenants with several sites —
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

## D-18 — Who tries the pages with assistive technology, and who reads the Japanese

**The question.** Two things in *The studio's first pages* need a person,
and the development team of this project are language models: a pass
through the pages with a keyboard, a screen reader and the other tools
that [the requirements](interface.md#how-conformance-is-shown) name; and
a reading of every Japanese text by somebody whose language it is. Who
does each?

**Why it matters.** Without the first, conformance to the standard is a
claim and not something shown, which the requirements forbid. Without the
second, the Japanese of the studio is a translation that nobody checked.

**Options.** The owner; somebody whom the owner names; somebody engaged
for it. The independent audit before the first real tenant is a separate
matter, and is not a substitute: it comes once and late.

**What is decided, and what is not.** The owner accepted the rule on
2026-12-31: one person makes the pass by hand; one person who reads
Japanese as their own language reads the words; the owner names each;
and the independent audit before the first real tenant replaces neither.
**Nobody is named. No pass is arranged, and no Japanese text has been
read by anybody whose language it is.** The entry stays open until both
names exist.

**When each is needed.**

**Both are named before the pages are built**: that is the recommendation
that the owner accepted. The first unit of RFC 002 that makes a page is
not handed over before. The reading of the foundation by the development
team does not wait for it.

- *The reader of the Japanese* reads the table of words of RFC 002
  before any sentence is written with it.
- *The person of the pass by hand* looks at the first shell of a page
  as soon as it exists, and does the pass in the last unit of RFC 002.

**It is a standing duty, not one visit.** The pass is due before every
release that changed a page ([the interface for
people](interface.md#how-conformance-is-shown)); a release that changed a
page and has no pass waits. If D-01's pages for visitors are built, each
presentation needs the pass too.

**The two roles touch.** The Japanese pages are tried with a screen
reader that is usual in Japan, so whoever makes that part of the pass
understands Japanese.

**What the architect prepares.** A protocol for the pass, with what to
try and what to record. The table of words, each with the sentence that
it stands in. And — because the pages run on a developer's machine only —
a way to look at every page without building the project: every page, in
every state and both languages, as files that open in any browser (unit
002-01 of RFC 002 delivers them). **The journey itself needs a running
studio, and where the person gets one is part of the answer**: on a
machine of their own, or on the account of the trials.

**What the owner's answer has to say.** Two names — the owner's own
counts, said in the owner's words — and whether somebody may be engaged
for payment.

## D-19 — The first customer

**The question.** For whom is teigdeig built first? It was the first half
of D-01, whose second half — what the public gets — is
[decided](#decided) as a direction.

**Why it matters.** The direction that was decided still has to be
confirmed with the people it is for, before pages are designed. And the
first customer decides what D-01 left exploratory: how much of a
presentation a tenant can configure, which kinds of media matter, and
whether search, private delivery or several sites are in scope. The
starting documents name seven kinds of customer and four ways to position
the product, and choose none.

**What the owner's answer has to say.** Candidate tenants by name, or who
speaks with them; and whether the level of accessibility that was decided
for the studio (D-13) is also the level for the pages that visitors get.
The architect supplies the questions to ask them.

## D-20 — The account and the domain for the trials

**The question.** Which account, and which domain? D-06 decided *how*
trials reach the real platform ([decided](#decided)). It could not decide
with what: those are facts that only the owner has.

**What the owner's answer has to say.**

1. **Which account.** It has no method of payment and no subscription —
   the architect does not know whether the owner's accounts do — it is
   used for nothing else, and the owner is its only member.
2. **Which domain, or that there is none yet.** On the provider's free
   plan a domain is added whole: all of its name servers move to the
   provider, and a part of a domain cannot be delegated without the plan
   for enterprises. **A domain that the owner already uses for something
   else is therefore not suitable.** It is registered elsewhere than at
   the provider. Without a domain the trials still run, on the one name
   that each Worker gets, and nothing about names for tenants can be
   tried.
3. **Whether a tenant's own domain may be tried** on that account, which
   needs payment information there, or is left untried for now.

**What the owner does, and nobody else can.** Create the token and the
protected environment on the host of the repository, from a checklist
that the architect writes with the RFC of the milestone: what the token
may do and until when; that only the trunk deploys; that a run needs the
owner's approval.

## D-21 — The first real tenant

**The question.** D-17 decided that real tenants *may* come before a first
major version, as a pilot ([decided](#decided)). It started none. That it
happens, for whom, on which terms and on which installation is [a
threshold of the roadmap](../project/roadmap.md), and it is taken by the
owner in words that name the tenant.

**When it can be asked.** When every condition that the roadmap lists
before a first real tenant is met with evidence. As the milestones stand,
export and a rehearsed restore come with *Operations* and the independent
reviews with *Hardening*: **a pilot is not early**. It follows those two.

**What the architect supplies then.** The evidence for each condition,
and a draft of the terms. The terms say at least: that interfaces may
change; that the tenant's content is exported on request and never
withheld; that the platform carries the tenant's data through every
change of teigdeig; what is not promised — availability, support; what is
kept about people; whether anything is charged (D-07 is open); and how
the pilot ends. A
term that is given to a tenant is a promise of the installation that
serves it, not of a version of teigdeig
([0017](../adr/0017-schedule-and-versions.md), rule 12).

**Also to be answered then:** whether the pilot runs on the baseline
without payment, which does not promise to stay up
([0018](../adr/0018-the-baseline-needs-no-payment.md)), or on a paid
plan; and who operates it. D-06 covers trials only.

## D-22 — Who reviews independently, and what it may cost

**The question.** Three things have to be done by somebody who did not
build teigdeig, before the first real tenant: a review of security, a
test of penetration (Q-SEC-14), and an audit of accessibility with people
who use assistive technology every day (Q-ACC-6). Who does them, and may
they cost money?

**Why it matters.** The project does not rest on paid operation
([0018](../adr/0018-the-baseline-needs-no-payment.md)); that record is
about the provider of the platform, and says nothing about paying a
person for a review. Nobody is named for any of the three, and none can
be done by the development team or by the architect, who are language
models and who built what is to be reviewed.

**Recommendation.** Decide before *Operations* ends, so that *Hardening*
does not begin with a search. A review by a second automated reader is
worth doing and is done at every release; it is not what these three
requirements mean.

## How a decision is taken

The owner answers. The architect records the answer — as a decision record
when it shapes the architecture, as a change of the requirements
otherwise — and the entry moves from this page to the table below. A
number is never given to another decision.

## Decided

| # | Decision | The owner's answer | When | Where it lives now |
|---|---|---|---|---|
| D-01 | What the public gets | "Accepted as recommended." Structured content, always. As the direction: pages baked at publication from presentations that the platform makes and the tenant configures; nothing is rendered when a visitor asks. It is a direction: the design is an RFC, and no milestone is authorized by it. Who the first customer is stays open as D-19 | 2026-12-31 | [Goals](../product/goals.md); the roadmap, *What visitors get* |
| D-02 | The languages of the studio | English and Japanese, from the first page. Which languages content can be in is a separate matter, and is not limited by this | 2026-12-31 | [Q-LNG-3](quality.md#languages); [the interface for people](interface.md#languages) |
| D-06 | How trials reach the real platform | "Accepted as recommended." On an account with no method of payment that is used for nothing else. Deployments only from continuous integration, started by hand, with a token that can do nothing outside that account; nobody deploys from a desk, and no agent of the project holds a credential. A domain, if there is one, is registered elsewhere than at the provider. The studio is up only for the length of a run, with a key made for that run. Which account and which domain stay open as D-20 | 2026-12-31 | The roadmap, *Evidence on the real platform*; [0018](../adr/0018-the-baseline-needs-no-payment.md) |
| D-11 | Licences that dependencies may have | The five that the `deny` gate allows: Apache-2.0, MIT, BSD-3-Clause, Unicode-3.0 and Zlib. Another licence needs the owner's word | 2026-12-31, with the release of 0.1.0 | `deny.toml`; [how the project works](../project/process.md#what-needs-whose-word) |
| D-13 | The level of accessibility | WCAG 2.2, level AA, for the studio | 2026-12-31 | [Q-ACC-1](quality.md#accessibility); [the interface for people](interface.md#accessibility) |
| D-17 | Whether real tenants may come before a first major version | "Accepted as recommended." They may: a pilot in series 0, by invitation, on written terms; a first major version is decided afterwards, on what the pilot showed. **This allows a pilot to be proposed. It starts none**: the first real tenant is a threshold of its own, D-21 | 2026-12-31 | The roadmap, *Thresholds* |

**About D-01, D-06 and D-17.** The owner accepted the three
recommendations in one answer, and asked that each be verified before it
was recorded. They were read by a reviewer who had not written them.
Each held as a rule or a direction, and none answered the "who" or
"which" in its title; recorded under their old titles they would have
read as complete. So each is recorded here for exactly what it decides,
and what it leaves open has a number of its own. D-18 was accepted in the
same answer and stays open: its rule is accepted, and its question —
who — is not answered.

**What D-01 commits to, and what it does not.** The direction rules out
rendering on request. **The architect reads it as also ruling out a
tenant's own markup and code** — "the platform provides and the tenant
configures" — because then nothing needs to be cleaned, and a tenant's
page cannot attack the studio beside it. That reading is not in the
words that the owner accepted, and the RFC of the pages has to put it
to the owner. It does
not decide the design. Known to follow, and left for the RFC: a corrected
presentation reaches a site only with its next publication, because a
published release never changes; a change of configuration bakes every
page again, inside the limits of a publication; every presentation needs
its own pass by hand; and the addresses of pages become something that
visitors link to, which the provisional contract does not cover yet.

**What D-06 does not carry.** Running the studio or the probe on a real
account changes a rule of [the development sign-in](../adr/0014-development-sign-in.md),
which hands its key to the local runtime only, and a sentence of the
threat model, which says that the probe is never deployed. That is a
change at a security boundary. It is made by the RFC of the milestone,
as an amendment of that record, and needs the owner's word there. The
RFC also has to answer what the independent reading found missing: that
a Worker gets a public name by default, which has to be switched off;
that the key of a run carries an end that the Worker enforces, so that a
run that dies leaves nothing open; that the key never appears in a log;
what the token may do and when it ends; and that a run ends by listing
what is left on the account.

**About D-02 and D-13.** The owner accepted both and added that
accessibility and the experience of use need more thought than a level
and two languages: the people who may run a tenant, and the people who
read a tenant's site, are of every kind. That thought is on the pages
[the people](../product/people.md) and [the interface for
people](interface.md). It goes beyond what was decided, and what goes
beyond is marked there as the architect's working assumption.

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
