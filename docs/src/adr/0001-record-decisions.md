# 0001 — Decisions are recorded, and how

**Status.** Accepted

## Context

teigdeig starts from an idea and a set of outline documents that leave many
questions open on purpose. Choices that shape the system for years are made
in its first days. Without a record, a later reader sees what the code does
and cannot see what it was chosen over, and the same alternatives come back
as new proposals.

The project is driven by RFCs. An RFC describes a piece of work: its
design, its acceptance criteria, its evidence. A decision that outlives the
work it was made in needs a place of its own.

## Decision

1. Every decision that affects cost, security, tenant isolation,
   portability, compatibility or operations is written as a decision
   record in `docs/src/adr/`, numbered from `0001` in the order of
   writing. Numbers are never reused.
2. A record has the parts and uses the status words that
   [the index](index.md) defines.
3. A record is changed only to correct an error of fact, to add a
   cross-reference, or to change its status. A decision that changes gets
   a new record.
4. RFCs cite records, and records cite RFCs. An RFC that needs a new
   decision brings the record with it.
5. What is *not* decided is recorded as well, in
   [the open decisions](../requirements/open-decisions.md), with the name
   of who decides it and what they need in order to decide.

## Alternatives

- **Decisions inside RFCs only.** An RFC moves to `done/` and becomes
  history; a decision in force would have to be found in a finished
  document about something else.
- **A wiki or an issue tracker.** It would not be versioned with the code
  that it explains, and it would not be read by the gates.

## Consequences

- A reader finds what holds, and why, in one folder.
- Writing a record costs some minutes for each decision. That is the
  price of not deciding by accident.

## Revisit when

The number of records makes the index hard to read. Then the index is
grouped by subject; the records stay.
