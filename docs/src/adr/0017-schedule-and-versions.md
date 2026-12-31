# 0017 — A schedule without dates; versions and the release cycle

**Status.** Proposed

This record is a proposal of the architect. The schedule, its milestones
and every major version are the owner's to authorize. It was revised on
2026-12-31 after the owner's first review, which asked for more detail,
for the versions after 0.9.0 to be thought through, and for this to be
plain: **the step from 0 to 1 is taken by the owner's explicit decision
and by nothing else.**

The rules are stated here. How they are carried out, step by step, is on
the page [versions and releases](../project/releases.md).

## Context

The project is schedule-first and design-first, and its work is driven by
RFCs. Its schedule is not a calendar: the people and agents who do the
work are not on a fixed timetable, and a date would be either padding or a
promise that nobody can keep. What a schedule must still give is an order,
a scope for each step, and a way to know that a step is finished.

A version number is read by people who were not there when it was chosen.
Three misreadings have to be made impossible:

- that 0.10.0 is an earlier version than 0.9.0, or the same as 0.1.0;
- that 1.0.0 is simply what comes after 0.9.0;
- that a `1` somewhere — in a tag, in an address, in the name of a
  format — says that something is stable.

## Decision

### The schedule

1. **The schedule is a list of milestones in order**, kept in
   [the roadmap](../project/roadmap.md). A milestone has a name, a
   purpose, the RFCs that belong to it, and exit criteria that can be
   checked. It has no date, unless a date is necessary and the roadmap
   says why.
2. **A milestone is known by its name.** Documents name a milestone that
   is not released by its name — *Hostnames and delivery* — and not by a
   number, because the order of the milestones can change and a name
   cannot.
3. **A milestone is one release.** It gets its version when its release
   is prepared: the next number in line. Two milestones that are built
   side by side are numbered in the order in which they are released.
   The roadmap shows, beside every milestone that is not released, the
   number that the present order would give it. Those numbers are a
   forecast, and the roadmap says so.

### The numbers

4. **A version is three numbers, `MAJOR.MINOR.PATCH`**, as [Semantic
   Versioning 2.0.0](https://semver.org/spec/v2.0.0.html) defines them.
   Each part is a whole number and is compared as a number: 0.10.0 comes
   after 0.9.0, and 0.2.10 after 0.2.9.
5. **All three numbers are always written.** Nobody writes "0.1" or
   "0.10": written short, the tenth release of milestones cannot be told
   from the first.
6. **A tag is the version and nothing else**: `0.1.0`, without a letter
   in front.

### Series 0

7. **While the first number is 0, the second counts releases of
   milestones, and it has no upper limit.** After 0.9.0 comes 0.10.0,
   then 0.11.0, for as long as the owner has not decided otherwise.
   Nothing about the number 9 ends the series.
8. **The third number counts corrections** to a released milestone.
9. **Nothing is promised to stay compatible in series 0.** A change that
   breaks something that worked is allowed, and is named as such in the
   changelog, with what a user of the earlier version has to do.

### The first major version

10. **1.0.0 is not a milestone, and no amount of finished work leads to
    it.** It is a statement of the owner: that teigdeig is offered with
    promises of compatibility, from this version on.
11. **It is made by the owner's explicit decision.** The decision names
    the version — "release 1.0.0" — and is recorded, with its date, in a
    decision record of its own. Nothing else is read as that decision:
    not the authorization of a milestone or of a roadmap, not the
    approval of a release of series 0, not the acceptance of an RFC, not
    a list of conditions that are all met.
12. **Before the question is put**, three things exist: an RFC that says
    exactly what is promised from 1.0.0 on; the conditions of readiness
    in the roadmap, each met with evidence; and the architect's
    readiness report. They make the decision possible. They do not make
    it.
13. **The tools refuse a first number other than 0** in the version of
    the workspace until that decision is recorded: a check of the
    `policy` gate. The same holds for every later major version.

### Other things with a number

14. **A version of an interface is not the version of the product.** The
    public contract, the studio's interface for programs and the format
    of an export each have a version of their own, which says whether
    that interface is provisional or promised. A step of one of them
    from provisional to promised — from `v0` to `v1` — is a promise of
    compatibility, so it is the owner's explicit decision as well, taken
    for that interface alone.
15. **1.0.0 needs promised interfaces; a promised interface does not
    need 1.0.0.** The owner may promise the public contract earlier, for
    a pilot for example, and the product stays in series 0.
16. **Numbers that only count promise nothing.** The layout of the
    bucket, the formats of its objects, the versions of a schema and the
    migrations of the databases are numbered from 1 because they are the
    first of their kind. [The page of versions](../project/releases.md#the-numbers-of-teigdeig)
    lists every number that the project has, with what it counts.

### The cycle of a release

17. **A milestone goes through five steps**: plan, design, build, verify,
    release. The owner authorizes the milestone at the first step and
    approves the release at the last; between them the architect manages.
18. **Between releases the trunk does not carry the number of a
    release.** After a release, the version of the workspace is the next
    one with `-dev` behind it, so that nothing built from the trunk can
    be taken for a release.
19. **A release is corrected forward.** In series 0 only the newest
    release is corrected. A correction is first a change on the trunk.
    Where the trunk has moved on, the correction release is cut from a
    branch that starts at the tag and takes over that change and nothing
    else.
20. **Every change that a user or an operator can notice is recorded in
    the changelog**, under the version that brings it.

### Who decides

21. **The architect manages the schedule and the owner decides it.** The
    architect may reorder work inside an authorized milestone. Changing a
    milestone's purpose or its exit criteria, adding, dropping or
    reordering milestones, every release, and every step from
    provisional to promised need the owner.

## Alternatives

- **Dates and sprints.** They fit a team with a fixed capacity. Here they
  would measure nothing.
- **Continuous release without milestones.** Nothing would mark the
  points at which security and documentation are checked as a whole.
- **A fixed number for every milestone from the start.** It is what the
  first form of this record said. Two milestones that do not depend on
  each other — as the first two after the foundation — can finish in
  either order, and then either the numbers run against time or a
  finished milestone waits for an unfinished one.
- **1.0.0 as the last milestone of the roadmap.** It reads as a promise
  that the list is complete, and it puts the decision into the hands of
  whoever finishes the list.
- **Calendar versions** (`2027.1`). They say when and not what, and the
  project has no calendar.
- **Staying in series 0 without saying what 1.0.0 would mean.** Then
  "0" says nothing either. The roadmap says what the step would mean,
  and leaves the time open.

## Consequences

- Progress is reported as criteria met, not as time spent.
- A milestone that turns out too large is split by a change to the
  roadmap, with the owner's word, not by quietly moving its criteria.
- A reader cannot learn from a number alone how far the product is. The
  roadmap has to say it in words, at its top.
- Real tenants and 1.0.0 are two questions. Whether the first real tenant
  comes before 1.0.0 — a pilot in series 0 — is an open decision of its
  own ([D-17](../requirements/open-decisions.md)).

## Revisit when

- The project gets users who need dates — a customer with a launch, for
  example. Then a date enters the roadmap for that reason, with its
  reason.
- Something is deployed that must be corrected while the trunk is ahead.
  Rule 19 has not been used yet.
