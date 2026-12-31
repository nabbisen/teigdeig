# Versions and releases

What a version number of teigdeig means, how a release is made, and how
the step to a first major version is taken. The rules are decided in
[record 0017](../adr/0017-schedule-and-versions.md), which is a proposal
until the owner authorizes it; this page says how they are carried out.

## Reading a version

A version is three whole numbers with points between them:
`MAJOR.MINOR.PATCH`.

| Read | As | Not as |
|---|---|---|
| `0.10.0` | Series 0, the tenth release of a milestone | "0.1", or something before 0.9.0 |
| `0.9.0` → `0.10.0` → `0.11.0` | The order in which they come | A series that ends at 9 |
| `0.2.1` | The first correction of 0.2.0 | A milestone |
| `0.2.0-dev` | The trunk on its way to 0.2.0. Not a release | 0.2.0 |
| `0.2.0-rc.1` | The first candidate of 0.2.0 that was tried somewhere. Not a release | 0.2.0 |

Each number is compared as a number, from the left. With what may stand
behind the third number, the order is:

```text
0.1.0  <  0.2.0-dev  <  0.2.0-rc.1  <  0.2.0  <  0.2.1  <  0.9.0  <  0.10.0
```

All three numbers are always written, and a tag is the version alone:
`0.10.0`.

## The numbers of teigdeig

The project has several things with a number. Only the first three rows
say anything about a promise.

| What | Looks like | Counts | A step is |
|---|---|---|---|
| **The release** | `0.1.0` | Releases, as on this page | The owner's approval; for the first number, the owner's explicit decision |
| **The public contract** | `/content/v0/…` | Contracts that cannot be read as one another. `v0` is provisional: it may change with any release | The owner's explicit decision: a promise of compatibility ([0016](../adr/0016-provisional-public-contract.md)) |
| **The studio's interface for programs** | `/v0/…` | The same, for the studio. It is for development, and is not offered to tenants | The same |
| The layout of the bucket | `v1/tenants/…` | Layouts. `v1` is the first. It is not an interface: only teigdeig reads the bucket | The architect's, by a decision record |
| The format of an object in the bucket | `teigdeig.site-pointer/1` | Formats of that object. A reader refuses a format that it does not know | The same |
| The version of a schema | `"schema_version": 1` | The versions of one kind of content | Part of the content model |
| A migration | `0001_registry.sql` | The changes of a database, in order. A released migration is never edited, and the `policy` gate holds each to the digest that it was released with | Whoever changes the schema, by a new file |
| An RFC, a decision record, an open decision, a requirement | `RFC 002`, `0017`, `D-06`, `Q-ACC-1` | Documents. A number is never given to another | — |

**A `1` in the lower rows promises nothing.** The layout `v1` and the
format `/1` are numbered from 1 because they are the first of their kind,
and both can be replaced in series 0. A `0` in the upper rows says
"provisional" on purpose. The two conventions are kept apart by where
they are used: what others build on starts at 0 and is promised by a
decision; what only teigdeig reads counts from 1.

The version of the product and the version of an interface move
independently. A release of series 0 may promise the public contract as
`v1`; a release may change `v0` without becoming another series.

## Series 0

Everything before a first major version.

- The second number counts releases of milestones and has no upper limit.
- Nothing is promised to stay compatible: not an address, not a format,
  not a schema of a database, not the way to set it up.
- **A change that breaks is said to break.** In the changelog it stands
  under *Changed, and not compatible*, with what somebody who used the
  earlier version has to do.
- **Data.** As long as nothing is deployed with data that somebody wants
  to keep, a release may ask for an empty start. From the first
  deployment whose data is to be kept — the owner decides when that is —
  every release brings the migration from the release before it, and the
  migration is tested.
- **Only the newest release is corrected.**

## The states of a version

| State | Means | The version of the workspace | Where it is said |
|---|---|---|---|
| In work | A milestone is being built on the trunk, which is on its way to the next number | `0.2.0-dev` | The roadmap |
| Candidate | Its exit criteria are met; the readiness report is with the owner | `0.2.0-dev`, or `0.2.0-rc.N` if it has to be tried somewhere first | The roadmap; the report |
| Released | The owner approved; the tag exists | `0.2.0` on the tagged commit, and on no other | The tag; the changelog |
| Corrected | A correction was released | `0.2.1` on its tag | The tag; the changelog |

The suffix `-dev` is a proposal of record 0017 and is used from the
moment that record is authorized. Until then the trunk keeps the number
of the last release, and the changelog's section *Unreleased* says what
is new.

## The cycle of a milestone

| Step | Who | What exists at its end |
|---|---|---|
| 1. **Plan** | The architect proposes, the owner authorizes | The milestone in the roadmap, with its purpose and its exit criteria. It has no number yet: it gets the next one when its release is prepared |
| 2. **Design** | The architect; the owner where an RFC changes a goal, a security boundary, a promise of compatibility or a major choice of technology | The RFCs of the milestone, accepted. The open decisions that it needed, answered |
| 3. **Build** | The development team, unit by unit, from handoffs | Each unit on the trunk behind the gates, with its review request |
| 4. **Verify** | The architect | Each unit reviewed. Then, for the milestone as a whole: the exit criteria with evidence; the security review repeated and the threat model current; the documentation compared with what was built; the changelog complete |
| 5. **Release** | The architect prepares, the owner approves | The readiness report; the owner's approval; the tag |

A step is not started before the one before it has ended for that part of
the work. Design of a later milestone may run beside the building of an
earlier one.

## Making a release

What the architect does after the owner has approved. It is a list
because it is done seldom and must be done the same way.

1. **The release commit**, on the trunk, changes only what the release
   itself is:
   - the changelog: the section of the version gets its date, and a new,
     empty *Unreleased* stands above it;
   - the roadmap: the milestone is *Released*;
   - the RFCs of the milestone move to `rfcs/done/` with `Implemented
     (0.2.0)`, together with the index;
   - the exit criterion "the owner approved" gets its evidence: the day,
     and what was approved in the owner's words;
   - the version of the workspace loses its suffix;
   - every migration that the release brings is added to the list of
     released migrations in `tools/checks/release.py`, with its digest:
     from then on the `policy` gate refuses a change of it.
2. **Every gate holds** on that commit, locally and then in continuous
   integration. The digests of the built modules are noted.
3. **The tag** is made on exactly that commit, when its run is green: an
   annotated tag whose message says what the release is and who approved
   it. It is pushed. A tag is never moved and never deleted.
4. **The trunk moves on**: the next commit sets the version of the
   workspace to the next one with `-dev`.
5. **Nothing else is published** — no page of the release on the host,
   no package, no deployment — unless the owner asked for it by name.

A release that was approved and then cannot pass step 2 is not released.
The approval was for a state, and the state has to be the one that is
tagged.

## Correcting a release

1. The defect is corrected on the trunk first, with a test that fails
   without the correction.
2. If the trunk holds nothing but corrections since the tag, the
   correction release is made from the trunk.
3. Otherwise a branch `release/0.2` starts at the tag `0.2.0`. It takes
   over the correcting commits from the trunk and nothing else. It is the
   only kind of branch besides the trunk, it is never merged back, and it
   ends with the next release of a milestone.
4. The correction is a release like any other: the gates, the changelog,
   the owner's approval, the tag `0.2.1`.

Nothing has been corrected this way yet. Before something is deployed, a
correction simply goes into the next release.

## The step to a first major version

**1.0.0 is not on the schedule.** It is the owner's statement that
teigdeig is offered with promises of compatibility, and it is made when
the owner decides to make it.

```text
 conditions of readiness, each met with evidence   (the roadmap)
 an RFC: exactly what is promised from 1.0.0 on
 the architect's readiness report, with a recommendation
            │
            ▼
 the owner's explicit decision: "release 1.0.0"        ← the only thing that is the decision
            │
            ▼
 a decision record that quotes it, with its date
            │
            ▼
 the check of the policy gate is changed to allow the first number 1
            │
            ▼
 candidates `1.0.0-rc.N` are tried; the release is made as above
```

What is **not** the decision, however it is worded:

- the authorization of a roadmap or of a milestone, also of the last one;
- the approval of a release of series 0;
- the acceptance of an RFC, also of the RFC about 1.0.0;
- every condition of readiness being met;
- a remark that it is time.

The architect asks the question in one sentence that can be answered with
yes or no, in a message that asks nothing else. If the answer leaves a
doubt, the answer is no.

**The same form is used for an interface** that goes from provisional to
promised — the public contract from `v0` to `v1`, for example — with the
interface in place of the product, and without the change to the check.

**Every later major version** is decided the same way.

## What a reader can rely on

| If you see | You know |
|---|---|
| A tag `0.x.y` | The owner approved exactly this commit as a release. Nothing is promised to stay compatible |
| `-dev` or `-rc.N` in a version | It is not a release |
| `v0` in an address | The interface is provisional |
| A tag `1.0.0` | The owner decided it, on a day that a decision record names |
