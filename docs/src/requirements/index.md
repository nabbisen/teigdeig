# Requirements

The requirements say what teigdeig must do and how well. They stand
between [the goals](../product/goals.md), which say why, and [the
design](../design/architecture.md), which says how.

## Where they come from

The project started from four documents that its owner supplied: a
request for proposals, a project plan, a specification of system
requirements and a discussion of business planning. They are not part of
this repository. All four call themselves proposals — none of their
several hundred statements was an approved decision — and they disagree
with each other in places.

The requirements here are therefore **not a copy** of those documents.
They are what the project stands behind after reading them: sorted,
reduced, reworded so that each can be checked, and marked with how firm
each one is. Where teigdeig went another way than the starting documents
suggest, [the departures](../project/departures.md) say where and why.

## How to read a requirement

```text
F-PUB-3   A publication is all or nothing …      Established      Built
│         │                                      │                │
│         what must hold                         how firm it is   how far it is
identifier: never reused, never renumbered
```

**Standing** — how firm a requirement is:

| Standing | Meaning |
|---|---|
| **Established** | Given by the owner at the kickoff, or common to the starting documents and uncontested. Changing it changes the project. |
| **Working assumption** | Chosen by the architect so that work can proceed. It is recorded, and it is revisited when evidence or a decision arrives. |
| **Open** | Needs a decision of the owner. The number of [the decision](open-decisions.md) is given. |

**State** — how far it is:

| State | Meaning |
|---|---|
| **Built** | In 0.1.0, with a test that fails without it. |
| **Partly** | Part of it is built; the cell says which part is not. |
| **Planned** | Belongs to the milestone that is named. The names are those of [the roadmap](../project/roadmap.md); the order of the later milestones is a proposal. |
| **Later** | Wanted, and not placed in a milestone. |

A requirement that is *Established* and not *Built* is a debt that the
roadmap has to pay before the first real tenant. A requirement that is
*Open* is not built beyond what keeps every answer possible.

## The pages

- [Functional requirements](functional.md) — what the system does, by
  capability.
- [Quality requirements](quality.md) — security, reliability, speed, cost,
  being understood, accessibility, languages, operation, and the
  engineering itself.
- [The interface for people](interface.md) — what the requirements about
  being understood, accessibility and languages mean, why, and how each
  is shown to hold. [The people](../product/people.md) says for whom.
- [Open decisions](open-decisions.md) — what is not decided, who decides,
  and which work waits for it.

[The business rules](../product/business-rules.md) come first where they
apply: a requirement never contradicts one.

## How a requirement changes

A requirement changes through an RFC, like the design. The RFC that
implements a requirement names it; the RFC's acceptance criteria say how
it is checked; and when the work is released, the state here changes in
the same change. An identifier is never given to another requirement.

Two things change a requirement without an RFC of their own. An answer of
the owner to [an open decision](open-decisions.md) changes the standing
of the requirements that waited for it, in the change that records the
answer. And a requirement that is not built yet can be written down, as a
working assumption, together with the proposal of the RFC that names it:
it becomes firm when that RFC is accepted.

## From a requirement to its proof

For the requirements that are built, the chain can be followed:

| Requirement | Design | Proof |
|---|---|---|
| Tenancy and authorization | [Tenancy](../design/tenancy.md) | The `isolation`, `authorization` and `catalogue` tests |
| Content | [Content](../design/content.md) | The tests of the core, and `interface` |
| Publication | [Publication](../design/publication.md) | The `publication` tests |
| Delivery and hostnames | [Delivery](../design/delivery.md) | The tests of `teigdeig-delivery`, and the end-to-end gate |
| Security | [Security](../design/security.md) | The gates `policy`, `wasm` and `deny`, and all of the above |

[Testing](../design/testing.md) describes the levels.
