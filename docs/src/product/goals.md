# Goals and non-goals

This page says what teigdeig is meant to achieve and what it deliberately
leaves out. It is the reference for the question "does this belong in the
product?".

Each statement has a standing:

| Standing | Meaning |
|---|---|
| **Established** | Given by the owner at the kickoff, or common to all the documents that the project started from. Changing it changes the project. |
| **Working assumption** | Chosen by the architect so that work can proceed. Recorded, and revisited when evidence or a decision arrives. |
| **Open** | Needs a decision of the owner. Listed in [the open decisions](../requirements/open-decisions.md). |

## The goal

> Many independent tenants manage, shape and publish their own content
> through their own domains, on one shared and carefully governed
> foundation.

*Established.* Each part of the sentence is a commitment:

- **Many independent tenants.** A tenant is a boundary of ownership and of
  security. Sharing a platform does not mean sharing ownership or trust.
- **Their own content, their own domains.** What a tenant makes and where
  it appears belong to the tenant, and can leave with it.
- **One shared foundation.** One code base, one way of doing each thing. A
  tenant never needs a fork.
- **Carefully governed.** Publication is a controlled step with a history.
  The people who run the platform are bound by rules that the system
  enforces.

## Who it is for

**Open.** The first customer and the first job that teigdeig does for them
are not decided, and the decision shapes the content model and the public
output more than anything else
([decision D-19](../requirements/open-decisions.md)). What the public gets is
decided as a direction (D-01): structured content always, and pages baked
at publication.

*Working assumption*, until that decision: the people who use the studio
are **not developers** — editors and administrators of small
organisations, working in a browser. Beyond this nothing may be assumed
about them, nor about the visitors of their sites
([the people](people.md)). The people who run the platform are a
**small team**. The foundation is built for both: an interface that cannot
be misread matters as much as a correct one, and whatever needs an
operator's attention is a cost.

## Goals

### For tenants

| # | Goal | Standing |
|---|---|---|
| G1 | A tenant owns its content, its members and their roles, its settings and its hostnames | Established |
| G2 | People who are not developers can write, review, publish and take back content without help | Established |
| G3 | What is published is exactly what was meant to be published: never half of a change, never a draft | Established |
| G4 | An earlier state of a site can be served again, quickly and with certainty | Established |
| G5 | A tenant's site is reachable under the tenant's own domain | Established |
| G6 | A tenant can shape what it publishes — the kinds of content, their presentation — without code of its own | Established as a direction; its extent is open |
| G7 | A tenant can take its content elsewhere, in a documented form that needs no teigdeig to read | Established |
| G8 | The studio is accessible: usable with a keyboard, with a screen reader, on a small screen | Established; verified against WCAG 2.2, level AA, by the owner's decision of 2026-12-31 |
| G9 | The studio speaks the user's language, and content can be in languages other than the studio's | Established; English and Japanese first, by the owner's decision of 2026-12-31 |
| G18 | What a tenant publishes reaches every visitor who could read it: the platform loses nothing that an accessible page needs, and leads members towards it | Working assumption, from the owner's remark that members and visitors are of every kind ([the people](people.md)) |

### For the platform

| # | Goal | Standing |
|---|---|---|
| G10 | No tenant can read, change, or disturb another, by any path | Established |
| G11 | The platform can be run by a small team: little to operate, and nothing that is done by hand for each tenant | Established |
| G12 | The cost of serving a tenant is known, bounded and attributable to that tenant | Established |
| G13 | The platform starts with tens of tenants and reaches thousands without being redesigned | Established as a baseline for design, not as a forecast |
| G14 | What the platform claims about itself is true and can be shown | Established |
| G19 | The platform can be run without paying its provider, and without giving it a method of payment: at a small scale, and with stated limits | Established: the owner's direction of 2026-12-31, as worded in [0018](../adr/0018-the-baseline-needs-no-payment.md). What the baseline does not promise is stated there |

### For the project

| # | Goal | Standing |
|---|---|---|
| G15 | A design that stays clean, safe and robust as it grows, over one that is finished sooner | Established |
| G16 | Every important decision is written down with its reasons, and what is unresolved is named | Established |
| G17 | Documentation is part of the product, for those who use it, run it and change it | Established |

## The scale that the design assumes

*Working assumption.* The numbers come from the starting documents, where
they are a baseline for estimates and for tests, not a forecast:

- 10 to 100 tenants at first; a tested way to more than 1,000;
- about 100,000 public requests a month for a tenant, so about 100
  million a month for 1,000 tenants;
- far more reads than writes: 99 to 1, in the worst case 90 to 10;
- a custom hostname for every tenant.

What the starting documents ask for speed — half of the cached answers
within 50 ms, 95 % within 150 ms; 95 % of the others within 250 ms — are
kept as targets to measure against. Nothing has been measured yet
([validation](../design/validation.md)).

## Non-goals

*Established* for the road to the first major version, unless a decision
says otherwise:

| teigdeig is not | Why |
|---|---|
| **A place where a tenant runs its own code** — plugins, scripts on the server, Workers of its own | Code of a tenant inside the platform is the largest risk to every other tenant, and changes what the platform is |
| **A visual website builder** with free layout | It is another product. Customisation is configuration and content, within what the platform offers |
| **A shop, a customer database, a marketing suite, a library for media assets** | Each is a product of its own. Content management is the job |
| **A database of general use, or a host for applications** | The same |
| **A way to relate or query content across tenants** | It contradicts the boundary |
| **Physically separate infrastructure for every tenant from the first day** | Isolation is enforced logically, in layers, and placement can change later without a redesign ([0008](../adr/0008-tenant-data-and-its-placement.md)) |
| **A promise about residency of data, compliance or availability** | No such promise is made before the evidence and the obligations behind it exist |
| **Everything that every other content management system has** | Complexity is added when it has earned its place |

## When goals pull apart

When two goals cannot both be had, this order decides. *Established*, from
the owner's brief: a clean, safe and robust design, and interfaces that
cannot be misunderstood.

1. **The boundary between tenants** before any convenience.
2. **The integrity of what is published** before speed of publishing.
3. **Being understood** before being rich in features: an interface that
   does less and cannot be misread is better than one that does more and
   can.
4. **Evidence** before claims: what is not measured is said to be not
   measured.
5. **Less** before more: a mechanism is added when a need has shown itself.
