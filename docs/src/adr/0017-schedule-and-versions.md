# 0017 — A schedule without dates; versions and the release cycle

**Status.** Accepted

Proposed by the architect, and revised after the owner's first review,
which asked for more detail, for the versions after 0.9.0 to be thought
through, and for this to be plain: **the step from 0 to 1 is taken by the
owner's explicit decision and by nothing else.** The owner authorized the
record on 2026-12-31 and asked that it be verified once more before it
was recorded. That reading, by somebody who had not written it, found
eleven things to correct, and they are corrected here: among them that
the form of the decision for a first major version contradicted itself,
and that an interface could change its version without any check
noticing.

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
   [the roadmap](../project/roadmap.md). It has no dates, unless a date
   is necessary and the roadmap says why.
2. **A milestone is in one of four states.**
   *Outlined*: it has a name, a purpose and a scope. *Authorized*: it
   has exit criteria that can be checked, and the owner has authorized
   it by its name. *In work*. *Released*. Nothing is built for a
   milestone that is not authorized.
3. **Authorizing the roadmap is not authorizing its milestones.** The
   roadmap's authorization covers the order and the thresholds. Each
   milestone is authorized by itself.
4. **A milestone is known by its name** and has no number of its own:
   not a position in a list, and not a version before it is released.
   The order of the milestones can change, and a name cannot.
5. **A milestone gets its version when its release is prepared**: the
   next number in line. Milestones that are finished together are one
   release. The roadmap shows, beside a milestone that is not released,
   the number that the present order would give it, as a forecast.

### The numbers

6. **A version is three numbers, `MAJOR.MINOR.PATCH`**, as [Semantic
   Versioning 2.0.0](https://semver.org/spec/v2.0.0.html) defines them.
   Each part is a whole number and is compared as a number: 0.10.0 comes
   after 0.9.0, and 0.2.10 after 0.2.9.
7. **All three numbers are always written**, everywhere: in a version, a
   tag, the name of a branch. Nobody writes "0.1" or "0.10": written
   short, the tenth release of milestones cannot be told from the first.
8. **A tag is the version and nothing else**: `0.1.0`, without a letter
   in front. A tag is never moved and never deleted.
9. **No number is skipped and none is used twice.** A release that had
   to be withdrawn keeps its number and its tag.

### Series 0

10. **While the first number is 0, the second counts releases of
    milestones, and it has no upper limit.** After 0.9.0 comes 0.10.0,
    then 0.11.0, for as long as the owner has not decided otherwise.
    Nothing about the number 9 ends the series.
11. **The third number counts corrections** to a release.
12. **In series 0 the version number promises nothing.** A change that
    breaks something that worked is allowed, and is named as such in the
    changelog, with what a user of the earlier version has to do. The
    only things that are promised are the interfaces that the owner
    promised by name (rule 17). Today: none. A term that is given to a
    tenant — in a pilot, for example, that its data is carried through
    every change — is a promise of the installation that serves that
    tenant, made by whoever runs it. It is not a promise of a version.

### The first major version

13. **1.0.0 is not a milestone, and no amount of finished work leads to
    it.** It is a statement of the owner: that teigdeig is offered with
    promises of compatibility, from this version on.
14. **It is made by the owner's explicit decision, in the owner's own
    words, and those words contain `1.0.0`.** "Yes", "authorized",
    "accepted", "go on" and the like are not that decision, whatever
    they answer: the architect then says so and asks again. Nothing else
    is the decision either: not the authorization of a milestone or of a
    roadmap, not the approval of a release of series 0, not the
    acceptance of an RFC, not a list of conditions that are all met.
15. **The decision opens series 1; it does not release anything.** It is
    recorded, with its date and its words, in a decision record of its
    own. The release 1.0.0 is then prepared and approved like every
    release.
16. **Before the question is put**, three things exist: an RFC that says
    exactly what is promised from 1.0.0 on; the conditions of readiness
    in the roadmap, each met with evidence; and the architect's
    readiness report. They make the decision possible. They do not make
    it.

### Other things with a number

17. **A version of an interface is not the version of the product.** The
    public contract, the studio's interface for programs and the format
    of an export each have a version of their own, which says whether
    that interface is provisional (`v0`) or promised (`v1` and later). A
    promised version is offered beside the provisional one, not in its
    place ([0016](0016-provisional-public-contract.md)). Promising an
    interface is the owner's explicit decision, in words that name the
    interface and its version, taken for that interface alone.
18. **1.0.0 needs promised interfaces; a promised interface does not
    need 1.0.0.** The owner may promise the public contract earlier, for
    a pilot for example, and the product stays in series 0.
19. **Numbers that only count promise nothing.** The layout of the
    bucket, the formats of its objects, the versions of a schema and the
    migrations of the databases are numbered from 1 because they are the
    first of their kind. [The page of versions](../project/releases.md#the-numbers-of-teigdeig)
    lists every number that the project has, with what it counts.
20. **The tools hold the owner's numbers.** A check of the `policy` gate
    refuses a version of the workspace whose first number is not the
    decided one, and code that names an interface in another version
    than the promised one. Its two constants are the owner's: they
    change only after a decision that a decision record quotes, in a
    commit that does nothing else.

### The cycle of a release

21. **A milestone goes through five steps**: plan, design, build, verify,
    release. The owner authorizes the milestone at the first step and
    approves the release at the last; between them the architect manages.
22. **A release is the trunk at one commit.** The owner approves a
    commit; the release commit is its direct child and changes only what
    makes it a release. Work of a milestone that is not finished, and
    that is on the trunk, is in the release, and the changelog names it.
23. **Between releases the trunk does not carry the number of a
    release.** After the release of 0.1.0 the version of the workspace
    is `0.2.0-dev`: the next second number, with `-dev` behind it, so
    that nothing built from the trunk can be taken for a release.
24. **A release is corrected forward.** In series 0 only the newest
    release is corrected. A correction is first a change on the trunk.
    Where the trunk has moved on, the correction release is cut from a
    branch that starts at the tag and takes over that change and nothing
    else.
25. **A release that must not be used is withdrawn, not removed.** Its
    tag and its number stay. The changelog says under its heading that
    it is withdrawn, why, and which version to use.
26. **A release is a record of a state that the owner approved.** It
    does not say that the state may be deployed. Whether it may is said
    in the changelog and in the security policy.
27. **Every change that a user or an operator can notice is recorded in
    the changelog**, under the version that brings it.

### Who decides

28. **The architect manages the schedule and the owner decides it.** The
    architect may reorder work inside an authorized milestone. The
    owner's are: the order of the milestones; authorizing a milestone;
    changing its purpose or its exit criteria; adding or dropping one;
    every release; every step of an interface from provisional to
    promised; every major version.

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
- **A question that the owner answers with yes or no.** It is what the
  second form of this record said, beside "by name", and the two cannot
  both hold. An answer of one word is the answer that is most easily
  given to another question than the one that was meant.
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
- **What the tools do not hold.** A gate sees files. It cannot see a tag
  on the host, and it cannot keep somebody from changing the two
  constants: it makes such a change a visible one. A tag is kept from
  being moved or deleted by a rule of the host
  ([versions and releases](../project/releases.md#what-holds-a-tag)).

## Revisit when

- The project gets users who need dates — a customer with a launch, for
  example. Then a date enters the roadmap for that reason, with its
  reason.
- Something is deployed that must be corrected while the trunk is ahead.
  Rule 24 has not been used yet.
