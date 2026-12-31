# Versions and releases

What a version number of teigdeig means, how a release is made, and how
the step to a first major version is taken. The rules are decided in
[record 0017](../adr/0017-schedule-and-versions.md); this page says how
they are carried out.

**Two things are called a release in this project.** On this page a
release is a *release of teigdeig*: a version of the software, such as
0.1.0. A tenant's site also has releases — the unchangeable result of
each publication — and where both could be meant, the documentation says
*published release* for those.

## Reading a version

A version is three whole numbers with points between them:
`MAJOR.MINOR.PATCH`.

| Read | As | Not as |
|---|---|---|
| `0.10.0` | Series 0, the tenth release of a milestone | "0.1", or something before 0.9.0 |
| `0.9.0` → `0.10.0` → `0.11.0` | The order in which they come | A series that ends at 9 |
| `0.2.1` | The first correction of 0.2.0 | A milestone |
| `0.2.0-dev` | The trunk on its way to 0.2.0. Not a release | 0.2.0 |

Each number is compared as a number, from the left. The one thing that
may stand behind the third number is `-dev`, and it comes before the
release that it is on its way to:

```text
0.1.0  <  0.2.0-dev  <  0.2.0  <  0.2.1-dev  <  0.2.1  <  0.9.0  <  0.10.0
```

All three numbers are always written, and a tag is the version alone:
`0.10.0`. There are no numbered candidates: a build that is to be tried
before its release is known by its commit and by the digests of its
modules, which the `wasm` gate prints.

## The numbers of teigdeig

The project has several things with a number. Only the first four rows
say anything about a promise.

| What | Looks like | Counts | A step is |
|---|---|---|---|
| **The release** | `0.1.0` | Releases, as on this page | The owner's approval; for the first number, the owner's explicit decision |
| **The public contract** | `/content/v0/…` | Contracts that cannot be read as one another. `v0` is provisional: it may change with any release | The owner's explicit decision: a promise of compatibility ([0016](../adr/0016-provisional-public-contract.md)) |
| **A format of the public contract** | `teigdeig.content-index/0` | The same, for one document of that contract | The same |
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
independently. The owner may promise the public contract as `v1` while
the product is in series 0; `v1` is then offered beside `v0`, not in its
place. A release may change `v0` without becoming another series.

The `policy` gate reads the code for the upper rows: an address or a
format of an interface in another version than the promised one fails
it. Today every promised version is 0.

## Series 0

Everything before a first major version.

- The second number counts releases of milestones and has no upper limit.
- **The version number promises nothing**: not an address, not a format,
  not a schema of a database, not the way to set it up. The only things
  that are promised are the interfaces that the owner promised by name.
  Today: none.
- **A change that breaks is said to break.** In the changelog it stands
  under *Changed, and not compatible*, with what somebody who used the
  earlier version has to do.
- **Data.** As long as nothing is deployed with data that somebody wants
  to keep, a release may ask for an empty start. From the first
  deployment whose data is to be kept — the owner decides when that is —
  every release brings the migration from the release before it, and the
  migration is tested.
- **Only the newest release is corrected.**

## The states of a milestone, and of a version

A milestone:

| State | Means | Who moves it there |
|---|---|---|
| Outlined | It has a name, a purpose and a scope. Nothing is built for it | The architect |
| Authorized | It has exit criteria that can be checked, and the owner authorized it by its name | The owner |
| In work | Units of it are being built on the trunk | The architect |
| Ready for approval | Its exit criteria are met; the readiness report is with the owner | The architect |
| Released | The owner approved; the tag exists | The owner approves, the architect tags |

A version of the workspace says one of two things:

| The version | Means | Where |
|---|---|---|
| `0.2.0-dev` | Not a release: the trunk on its way to 0.2.0 | Every commit that is not a release commit |
| `0.2.0` | The release 0.2.0 | Its release commit, which the tag names, and no other |

The commit that follows a release commit sets the next second number with
`-dev`: after `0.1.0` it is `0.2.0-dev`. (The two commits that followed
the release of 0.1.0 still say `0.1.0`: the rule was accepted after
them.)

## The cycle of a milestone

| Step | Who | What exists at its end |
|---|---|---|
| 1. **Plan** | The architect proposes, the owner authorizes by the milestone's name | The milestone in the roadmap, *Authorized*, with its purpose and its exit criteria. It has no number yet: it gets the next one when its release is prepared |
| 2. **Design** | The architect; the owner where an RFC changes a goal, a security boundary, a promise of compatibility or a major choice of technology | The RFCs of the milestone, accepted. The open decisions that it needed, answered |
| 3. **Build** | The development team, unit by unit, from handoffs | Each unit on the trunk behind the gates, with its review request |
| 4. **Verify** | The architect | Each unit reviewed. Then, for the milestone as a whole: the exit criteria with evidence; the security review repeated and the threat model current; the documentation compared with what was built; the changelog complete |
| 5. **Release** | The architect prepares, the owner approves | The readiness report; the owner's approval; the tag |

A step is not started before the one before it has ended for that part of
the work. Design of a later milestone may run beside the building of an
earlier one.

## Making a release

It is a list because it is done seldom and must be done the same way.

1. **The owner approves a commit.** The readiness report names it, with
   the run of continuous integration on it. Nothing else reaches the
   trunk between that commit and the next step.
2. **The release commit** is the direct child of the approved commit, and
   changes only what makes it a release:
   - the version of the workspace loses its suffix;
   - the changelog: what stood under *Unreleased* becomes the section of
     the version, with its day, and *Unreleased* says "Nothing yet.";
   - the roadmap: the milestone is *Released*;
   - the RFCs of the milestone move to `rfcs/done/` with `Implemented
     (0.2.0)`, together with the index;
   - the exit criterion "the owner approved" gets its evidence: the day,
     the approved commit, and what was approved in the owner's words;
   - every migration that the release brings is added to the list of
     released migrations in `tools/checks/release.py`, with its digest.

   The `policy` gate refuses a release commit whose changelog still has
   something unreleased, or that brings a migration that is not listed.
3. **Every gate holds** on the release commit, locally and then in
   continuous integration. The digests of the built modules are noted.
4. **The tag** is made on exactly that commit, when its run is green: an
   annotated tag whose message says what the release is, who approved it
   and which commit was approved. It is pushed.
5. **The trunk moves on**: the next commit sets the version of the
   workspace to the next second number with `-dev`.
6. **Nothing else is published** — no page of the release on the host,
   no package, no deployment — unless the owner asked for it by name.

A release that was approved and then cannot pass step 3 is not released.
The approval was for a state, and the state has to be the one that is
tagged.

**A release contains the whole trunk.** Where two milestones are built
side by side and one is ready first, its release also holds the finished
units of the other. The changelog names them as what they are: parts of
work that is not complete. Two milestones that are ready together are
one release.

## What holds a tag

A tag is never moved and never deleted; a number is never used twice.
Three things stand behind that sentence, and they are not equally
strong:

- The procedure above, which whoever makes a release follows.
- The rule that nobody but the architect makes a tag, and only after the
  owner's approval ([how the project works](process.md#what-needs-whose-word)).
- The host refuses to move or to delete any tag, for everybody, by a
  rule of the repository that the owner asked for on 2026-12-31. A new
  tag can still be made. The trunk has a rule of the same kind: its
  history cannot be rewritten and it cannot be deleted.

The rule of the host was read back after it was set. It was not tried
against the tag `0.1.0`: a trial that failed would have removed what it
was meant to keep. No gate sees a tag: a gate reads files.

## When a release was wrong

**The tag is on the wrong commit, or the release must not be used.** The
tag stays where it is, and the number is spent. The release is
*withdrawn*: the first line under its heading in the changelog says so —
"**Withdrawn.**", why, and which version to use. The next number is the
release that should have been.

**The release has a defect.**

1. The defect is corrected on the trunk first, with a test that fails
   without the correction.
2. If the trunk holds nothing but corrections since the tag, the
   correction is released from the trunk, as `0.2.1`.
3. Otherwise a branch `corrections/0.2.0` — named after the release that
   it corrects, with all three numbers — starts at the tag `0.2.0`. Its
   version is `0.2.1-dev`. It takes over the correcting commits from the
   trunk and nothing else. Continuous integration is started for it by
   hand. It is the only kind of pushed branch besides the trunk, it is
   never merged back, and it ends when the next milestone is released.
4. The correction is a release like any other: the gates, the changelog,
   the owner's approval of a commit, the tag `0.2.1`. Its section of the
   changelog is then added to the trunk as well.
5. **A correction brings no migration.** A defect that cannot be
   corrected without one is corrected in the next release of a
   milestone; if it cannot wait, the release is withdrawn.

Only the newest release is corrected. Nothing has been corrected this way
yet: before something is deployed, a correction simply goes into the
next release.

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
 the owner's explicit decision, in the owner's own words,
 and those words contain "1.0.0"                       ← the only thing that is the decision
            │
            ▼
 a decision record that quotes the words, with their date
            │
            ▼
 the owner's constant of the policy gate is changed to 1,
 in a commit that does nothing else
            │
            ▼
 the trunk is 1.0.0-dev; the release 1.0.0 is prepared
 and approved like every release
```

The decision opens series 1. It is not the approval of the release
1.0.0, which follows like any other.

What is **not** the decision, however it is worded:

- "Yes", "authorized", "accepted", "go on", or any other answer that
  does not itself contain `1.0.0`;
- the authorization of a roadmap or of a milestone, also of the last one;
- the approval of a release of series 0;
- the acceptance of an RFC, also of the RFC about 1.0.0;
- every condition of readiness being met;
- a remark that it is time.

The architect asks in a message that asks nothing else. To an answer that
is not the decision, the architect says that it was not taken as one,
and asks again. It is a small burden on purpose: this is the one step
that cannot be taken back by a later release.

**The same form is used for an interface** that goes from provisional to
promised: the owner's words name the interface and its version — "the
public contract, v1" — a decision record quotes them, and the promised
version in the owner's second constant of the `policy` gate is changed in
a commit that does nothing else.

**Every later major version** is decided the same way.

## What a reader can rely on

| If you see | You know |
|---|---|
| A tag `0.x.y` | The owner approved the commit before this one as a release, and this one only makes it one. The number promises nothing about compatibility |
| `-dev` in a version | It is not a release |
| "Withdrawn" under a version in the changelog | Do not use it; the line says what to use |
| `v0` in an address, `/0` in a format of the public contract | The interface is provisional |
| A tag `1.0.0` | The owner decided series 1, in words that a decision record quotes |

What a tag does **not** say: that the release may be deployed. 0.1.0 must
not be: its changelog and [the security policy](https://github.com/nabbisen/teigdeig/blob/main/SECURITY.md)
say why.
