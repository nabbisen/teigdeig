# Unit 003-06 — The work of a statement does not grow

**RFC.** [RFC 003](../../accepted/003-the-foundation-corrected.md), part
E and acceptance criteria 8, 9, 13 and 14.
**Depends on.** 003-05 approved (by the order of the work only).

## Purpose

Five statements read more as a tenant stores more, against a rule that
the design states. After this unit none does, and a test measures every
statement of the catalogue, so that the next one is found when it is
written.

## Read first

1. RFC 003: finding 8; part E; risk 2.
2. The page *Publication* of the book, *The work is bounded*.
3. `crates/app/src/statements.rs` whole; both migrations.
4. `crates/testkit/src/sqlite.rs`: how a statement is run, and how the
   comparison of two tenants records statements.
5. The measurements of the reading.

## What changes

- The five statements: the insert of a publication, the freezing of its
  inputs, the list of a site's publications, the hostnames of a site,
  and the question about a last owner.
- One new migration for each database, with indexes only.
- The stand-in: the number of steps that SQLite reports for a statement.
- One test that measures every statement of the catalogue.
- The page *Publication*: the note about the two statements; the pages
  that list the migrations.

## What does not change

`migrations/*/0001_*`. What any statement answers. The contract of the
SQL port.

## Steps

1. **The test first**, in the working copy, against the statements as
   they are. It must fail for exactly the five, and for no other.
   Commit nothing that fails: the test enters the trunk together with
   the statements that pass it. If it fails for a sixth, stop
   and say so: that is a finding.
2. The two worlds, as the RFC describes them: ten times as many rows in
   every table, other tenants and other sites included; more than every
   limit of a list in both; what a statement is meant to read the same
   in both. Where no use case makes such rows, the test writes them.
3. For each statement, the case in which it reads most, written beside
   it, and a check of what the statement returned or changed.
4. A statement of the catalogue that the test does not run fails it.
5. **A follow-up of unit 003-01, before the migrations are touched:**
   the written list of foreign keys drives the tries. Today a key can
   be added to the list without an insert that tries it, and the test
   passes. Each key of the list carries its try, and a key without one
   fails the test. (The new migrations add indexes and no key; this
   step makes sure that the next one that does is noticed.)
6. The migrations and the statements, one statement at a time; each
   turns its line of the test from failing to passing.

## Acceptance checks

1. With the five statements as they are today, the test fails for each
   of them.
2. With the unit's statements, no statement does more than one tenth
   more steps in the larger world.
3. The `release` check holds: the released migrations are unchanged.
4. The contracts of the ports hold on the stand-in and in the local
   runtime with the new migrations. All eight gates hold.

## Evidence to hand in

For every statement of the catalogue: its case, and its steps in both
worlds, before and after. The query plan of each of the five, before and
after.

## When to stop and ask

- A statement legitimately does more work in the larger world.
- An index would change what a statement answers, or its order.
- The local runtime refuses an index that SQLite accepts.
