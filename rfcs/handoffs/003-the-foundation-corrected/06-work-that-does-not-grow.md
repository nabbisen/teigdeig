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
- **Two follow-ups of unit 003-05**, steps A and B. They come first,
  each in a commit of its own. A: `tools/checks`, its cases, and the
  rows of the pages *Testing* and *Development* that describe the
  checks. B: `crates/api/src/sign_in.rs`, `handlers.rs` and `view.rs`;
  the rules of `proofs` for the two names that move, with their
  cases; the row of the sign-in on the page *Security*, and the rows
  `proofs` of *Testing* and *Development*.

## What does not change

`migrations/*/0001_*`. What any statement answers. The contract of the
SQL port.

## Steps

**First, the follow-ups of unit 003-05.**

A. **Code of the product is compiled on no condition** (RFC 003, part
   B, rule 2, as the review of unit 003-05 widened it). The word
   `test` has its one place already. Three more ways let code of the
   product differ between the build that is tested and the build that
   is shipped, and the `policy` gate passes each today: a `cfg` that
   names something else (`debug_assertions`, a feature, a target), in
   any form — the attribute, `cfg!`, `cfg_attr`, `cfg_select!`;
   `debug_assert!` and its kin; and a feature that a crate of the
   product declares and the test kit switches on. Refuse all three:
   in a file of product code, a word that begins with `cfg` stands in
   the one place where `test` stands, and no word begins with
   `debug_assert`; a crate of the product has no `[features]`, and no
   dependency inside the workspace is given `features`. The tree has
   none of these today. The feature `compile-fail` of the test kit
   stays: the test kit is no part of the product. Cases for each
   form, and for what must pass; the pages say the rule as one
   sentence.

B. **The handlers see no ports** (RFC 003, part A, rule 6). Today the
   handlers read the ports and the principal from the caller and pass
   both to `open_session` and to `tenants_of`. So that file could
   still open a session on the caller's ports for another principal —
   the one that an address names, for one. `Caller` gets two
   functions in `sign_in.rs`: one opens a tenant's session for the
   caller, one lists the caller's tenants. `Caller::ports` goes; the
   handlers ask the caller and hold no ports. The rules of `proofs`
   move in the same commit: all four names — `open_operator`,
   `find_principal`, `open_session`, `tenants_of` — are named in the
   file of the sign-in, each once, and nowhere else in the product.
   `access.rs` does not change, and no answer of the interface does.

**Then the unit itself.**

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
5. Each form of step A fails the `policy` gate; what must pass,
   passes; and the three scripts of unit 003-02 find nothing unnoticed
   in what steps A and B changed of the checks.
6. After step B no function of the handlers names ports, a session
   opened in the handlers for a principal of one's choice does not
   compile — plant it, and hand in the compiler's words — and each of
   the four names fails the `policy` gate outside the file of the
   sign-in, and a second time inside it. The 185 end-to-end checks
   hold unchanged.

## Evidence to hand in

For every statement of the catalogue: its case, and its steps in both
worlds, before and after. The query plan of each of the five, before and
after.

## When to stop and ask

- A statement legitimately does more work in the larger world.
- An index would change what a statement answers, or its order.
- The local runtime refuses an index that SQLite accepts.
