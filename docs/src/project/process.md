# How the project works

teigdeig is built schedule first and design first: work is planned as
milestones, designed as RFCs, and only then implemented. This page says
who does what, which document answers which question, how a piece of work
gets from an idea to a release, and what needs whose word.

It describes how the team works. How somebody outside the team can take
part is a separate matter, and is in `CONTRIBUTING.md`.

## Three roles

| Role | Does | Decides |
|---|---|---|
| **The owner** | Reviews and authorizes | The goals, the schedule, what the product promises, where a security boundary lies, every release |
| **The architect** | Designs, schedules, hands work over, reviews | The architecture, within what the owner authorized |
| **The development team** | Implements, tests, verifies, reports | How to write what a handoff describes |

The architect built the foundation, 0.1.0, alone
([0002](../adr/0002-the-architect-builds-the-foundation.md)). From the next
milestone on
the development team implements, and the architect designs and reviews.

## Which document answers which question

| Question | Document | Where |
|---|---|---|
| What must the system do, and how well? | Requirements | [This book](../requirements/index.md) |
| What is not decided? | Open decisions | [This book](../requirements/open-decisions.md) |
| Which choice shaped the architecture, and why? | Decision record | [This book](../adr/index.md) |
| What will be built next, and how do we know it is done? | RFC | `rfcs/` |
| How is an RFC implemented and verified, step by step? | Handoff | `rfcs/handoffs/` |
| How does it work now? | Design pages, reference | This book |
| What changed for a user? | Changelog | `CHANGELOG.md` |
| In which order does it all come? | Roadmap | [This book](roadmap.md), `ROADMAP.md` |

A decision record and an RFC are different things. A record states one
decision and stays true for as long as the decision stands. An RFC
describes one piece of work, and becomes history when the work is done.

## From an idea to a release

```text
 roadmap          RFC                    handoff         trunk              release
 ───────          ───                    ───────         ─────              ───────
 milestone ──► Draft ► Proposed ► Accepted ──► units ──► work, unit by unit ──► verified ──► tag
 (owner                           (architect;            (each: gates,          (owner
  authorizes)                      owner where            review request,        approves)
                                   it is theirs)          review)
```

1. **Plan.** A milestone in [the roadmap](roadmap.md) has a purpose and
   exit criteria. The owner authorizes it.
2. **Design.** The architect writes an RFC: the problem, the design, what
   was considered instead, and acceptance criteria that can be checked.
   Nobody implements an RFC that is not accepted.
3. **Hand over.** The architect breaks an accepted RFC into *units* and
   writes a handoff for each.
4. **Build.** The development team implements one unit at a time on the
   trunk, behind [the gates](development.md#the-gates).
5. **Review.** For each unit the implementer hands in a review request, and
   the architect reviews it.
6. **Release.** When the exit criteria of the milestone are met, the
   release is prepared and the owner approves it.

## RFCs

An RFC lives in the folder of its state, and the folder is the truth:

| Folder | State | Meaning |
|---|---|---|
| `rfcs/draft/` | Draft | Being written |
| `rfcs/proposed/` | Proposed | Open for review. Nobody builds it yet |
| `rfcs/accepted/` | Accepted | The design is settled; work may start |
| `rfcs/done/` | Implemented | Released. The RFC is now a record |
| `rfcs/archive/` | Withdrawn, or Superseded | Not pursued, or replaced; kept as a record |

An RFC is never deleted, and its number is never given to another. The
rules are an RFC themselves: `rfcs/done/000-rfc-lifecycle-policy.md`. The
index of all RFCs is `rfcs/README.md`, and the `policy` gate checks that
folders, states, numbers and the index agree.

## Handoffs and units

A handoff says how to implement and verify an RFC. It lives in
`rfcs/handoffs/`, in a folder named like its RFC, and has no state of its
own: it is as current as its RFC.

- `README.md` is the entry point: the units and where each stands, what
  holds for every unit, and when to stop and ask.
- Each unit has a file. A unit is small enough to review in one sitting,
  and leaves the trunk passing every gate.

**A handoff never overrides its RFC.** If implementing shows that the
design is wrong, the work on that part stops, the architect changes the
RFC, and then the handoff. Nobody bends the code to a wrong sentence, and
nobody but the architect corrects the sentence.

## When a unit is done

A unit is done when all of this is true:

1. Its acceptance checks hold on a commit of `main` that the review
   request names.
2. Every gate passes on that commit in continuous integration.
3. Each test or check that the unit added was seen to fail once, with the
   defect that it guards against put back.
4. The documentation that the unit names is written.
5. The review request says exactly what was run and what was not.
6. The review approved it.

## The review request

The implementer writes one for each unit, in the form of
`rfcs/templates/review-request.md`. It names the commit, answers each
acceptance check with evidence, lists what was run with its result, says
what was *not* done or not run, and raises what the implementer noticed
and did not decide.

A request is not edited after it is handed in. If the review asks for
corrections, they are further commits, and a further request names the new
commit.

## The review, and its six outcomes

The architect reviews each request against the unit's acceptance checks and
against the design, in the form of `rfcs/templates/review.md`. A review
ends with exactly one outcome:

| Outcome | Meaning | Next |
|---|---|---|
| **Approved** | The unit is done. | The next unit may start |
| **Approved, with follow-ups** | The unit is done. Something that is not part of it should be done later. | The follow-ups are recorded where they belong: in a later unit, an RFC, or the roadmap |
| **Corrections needed** | The unit is not done, and what is missing is clear. | Further commits and a further request |
| **The design changes first** | The unit cannot be right as it is described. | The architect changes the RFC and the handoff; then the unit goes on |
| **Taken back** | The change harms the trunk and is reverted. | The unit starts again, usually with a changed handoff |
| **Needs the owner** | The review found something that only the owner can decide. | The question goes to the owner; work that does not depend on it goes on |

The review follows the push: the trunk is the place of integration, and
the gates are what protects it. What protects a release is the review of
every unit and the verification before the release.

## The trunk

The team shares one branch, `main`. This works because the owner schedules
the work so that one worker holds the trunk at a time. The one other
kind of pushed branch is the one that corrects a release while the trunk
has moved on ([versions and releases](releases.md#when-a-release-was-wrong)).

- A change is pushed only after the gates that it touches pass locally.
- Whoever pushes watches the run of continuous integration to its end. A
  red trunk is that person's only work until it is green again: fix
  forward, or take the change back.
- History is never rewritten, and nothing is pushed by force.

## A release

A release is the trunk at one commit that the owner approved, and its tag
is its version without a letter in front: `0.1.0`. A milestone is
released by the first release that is made after its exit criteria are
met. What a version means, the list of what a release commit
contains, how a release is corrected, and how the step to a first major
version is taken are on the page [versions and releases](releases.md);
the rules are in [0017](../adr/0017-schedule-and-versions.md).

Before a release:

1. **The exit criteria** of the milestone are checked one by one, with
   evidence.
2. **Security is reviewed again.** If the release brought a new flow of
   data, a connection to something outside, or a change to how access is
   decided, [the threat model](../design/security.md) is updated.
   Otherwise the existing controls are confirmed to hold.
3. **The documentation is compared with what was built**: requirements,
   design, reference, the states on the requirement pages.
4. **The changelog** names everything that a user or an operator can
   notice.
5. **The architect writes a readiness report** for the owner: what is in
   the release, the evidence, what is known not to work, and what is
   recommended.

Then the owner approves, and only then is the tag made. In the same change
the RFCs of the milestone move to `rfcs/done/`, with the version in their
status.

## What needs whose word

| Act | The architect | The owner |
|---|:-:|:-:|
| Accept a decision record or an RFC | ✓ | Where it changes a goal, a security boundary, a promise of compatibility or a major choice of technology |
| Reorder work inside an authorized milestone | ✓ | |
| Change the purpose or the exit criteria of a milestone; add or drop one | Proposes | ✓ |
| Answer an [open decision](../requirements/open-decisions.md) | Recommends | ✓ |
| Add a dependency | ✓ | A licence that is not on the list |
| Change a gate, a lint or a check | ✓ | The two constants of the check `release` that are the owner's: the decided major version, and the promised version of each interface |
| Authorize a milestone | Proposes it, with exit criteria | ✓, by the milestone's name. Authorizing the roadmap does not authorize its milestones |
| Accept a known risk, such as an advisory | Records it, with a reason | Where it touches a security boundary |
| Release: make a tag, publish anything | Prepares | ✓ |
| A first major version, and every step of an interface from provisional to promised | Prepares, and asks in a message that asks nothing else | ✓, in the owner's own words, which contain the version — `1.0.0`, or the interface and `v1`. "Yes" or "authorized" is not this decision |
| Deploy anywhere, or use a service outside the project | | ✓ |

The development team decides none of these. Where a lint, a check or a
sentence of a handoff stands in the way, that is a question to the
architect, and the answer is never to switch the check off.

## Working papers

Questions to the architect, review requests and reviews are working papers
of the team, and are not kept in the repository. What lasts of them enters
the repository through the architect: the state of each unit in the
handoff's `README.md`, and the evidence and the outcome of the milestone in
the RFC.
