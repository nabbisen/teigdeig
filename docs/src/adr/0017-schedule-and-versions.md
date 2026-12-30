# 0017 — A schedule without dates; versions and the release cycle

**Status.** Proposed

This record is a proposal of the architect. The schedule, its milestones
and the timing of major versions are the owner's to authorize.

## Context

The project is schedule-first and design-first, and its work is driven by
RFCs. Its schedule is not a calendar: the people and agents who do the
work are not on a fixed timetable, and a date would be either padding or a
promise that nobody can keep. What a schedule must still give is an order,
a scope for each step, and a way to know that a step is finished.

## Decision

1. **The schedule is a list of milestones in order**, kept in
   [the roadmap](../project/roadmap.md). A milestone has a purpose, the
   RFCs that belong to it, and exit criteria that can be checked. It has
   no date, unless a date is necessary and the roadmap says why.
2. **A milestone is one release.** Its number is its version.
3. **Versions follow Semantic Versioning.** Before 1.0.0 the second
   number counts milestones and the third counts corrections to a
   released milestone. Nothing is promised to stay compatible before
   1.0.0; what will be promised from then on is decided beforehand.
4. **A tag is the version and nothing else**: `0.1.0`, without a letter
   in front.
5. **The release cycle of a milestone** has five steps:
   1. *Plan.* The architect proposes the milestone's RFCs. The owner
      authorizes the milestone.
   2. *Design.* RFCs are accepted before their implementation starts.
   3. *Build.* The development team implements from handoffs, on the
      trunk, behind the gates.
   4. *Verify.* The architect reviews against the acceptance criteria.
      Before the release, the security review is repeated, the threat
      model is updated, and the documentation is compared with the
      implementation.
   5. *Release.* The architect writes a readiness report. The owner
      approves. Only then is the tag made.
6. **The architect manages the schedule and the owner decides it.** The
   architect may reorder work inside an authorized milestone. Changing a
   milestone's purpose or its exit criteria, adding or dropping a
   milestone, and the timing of 1.0.0 need the owner.
7. **Every change that a user or an operator can notice is recorded in
   the changelog**, under the version that brings it.

## Alternatives

- **Dates and sprints.** They fit a team with a fixed capacity. Here they
  would measure nothing.
- **Continuous release without milestones.** Nothing would mark the
  points at which security and documentation are checked as a whole.

## Consequences

- Progress is reported as criteria met, not as time spent.
- A milestone that turns out too large is split by a change to the
  roadmap, with the owner's word, not by quietly moving its criteria.

## Revisit when

The project gets users who need dates — a customer with a launch, for
example. Then a date enters the roadmap for that reason, with its reason.
