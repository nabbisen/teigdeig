# Unit 003-01 — A check for each claim that had none

**RFC.** [RFC 003](../../accepted/003-the-foundation-corrected.md), part D
and its acceptance criteria 7, 9, 13 and 14.
**Depends on.** Nothing.

## Purpose

Nine claims of the design are true today and would not be noticed if
they stopped being true. After this unit each has a test or a check that
fails with the defect planted, for the reason that the RFC names. No
code of the product changes.

## Read first

1. RFC 003: *What was found*, lines 6, 7 and 9; part D, whole. The last
   column of its table is part of the work.
2. The page *Testing* of the book, *Checking the tests*.
3. `crates/testkit/src/`: the fixtures, `sqlite.rs`, `bucket.rs` with its
   two ways of damaging an object, `faults.rs`; the tests of
   `publication`, `authoring`, `interface`, `isolation`.
4. `crates/port-contracts/src/sql.rs` and how the probe and `tools/e2e.py`
   ask the adapter for the same promises.
5. `tools/checks/release.py` and its cases in `tools/checks/selftest.py`.
6. `crates/core/src/content.rs`: the schemas and their versions.

## What changes

- Tests in `crates/testkit/src/`, and for the query string a case of
  the end-to-end gate (`tools/e2e.py`).
- One promise in `crates/port-contracts`, with what the stand-in, the
  probe and the end-to-end gate need in order to ask it.
- For each released version of a schema: a file in the repository with
  its fixed form, the test that compares, and the digest in
  `tools/checks/release.py`, with planted cases in the self-test.
- The sentences that become untrue (rule 6 of the handoff): the notes on
  the pages *Validation* and *Functional requirements*, and what the
  state of Q-ENG-9 says of these tests.

## What does not change

No file under `crates/core/src`, `crates/app/src`, `crates/api/src`,
`crates/delivery/src` or `workers/` outside its tests — except the one
function that writes a schema in its fixed form, if the core needs one,
and that function changes no behaviour. No migration. No statement.

## Steps

One row of part D at a time, each as: write the check; see it pass;
plant the defect; see it fail with the words of the last column;
restore.

1. **Another digest.** Use the way of damaging that keeps a digest. A
   document that has lost its digest is another case and exists already.
2. **Foreign keys.** The written list is the list of both migrations as
   they are; a key that is added later must be added to it. For each
   key that carries the tenant with another column: an insert that
   crosses tenants and is refused as a foreign key, and beside it the
   same insert within one tenant, which succeeds. For a key of one
   column — a site to its tenant, a membership to its tenant and to its
   principal — a reference to a row that is not there, and a sentence in
   the test on why nothing can cross there.
3. **One open publication.** Against the index itself: a plain insert
   through the stand-in, not the statement of the catalogue, which
   refuses by its own condition and never reaches the index. Then end
   the first publication and see the second insert succeed.
4. **Not deterministic.** The failure by its code, and no write in the
   record that the stand-in of the bucket keeps.
5. **A released schema.** The fixed form names every member of a schema
   and of each of its fields, one by one, so that a member that the code
   gains later changes the form. The `release` check fails for a listed
   file that has changed and for a listed file whose version is not in
   the code.
6. **The hostname that is not listed.** Publish, then ask.
7. **Another tenant's identifiers.** No operation is skipped. Where an
   operation has no identifier to cross, say in the test why it is still
   tried, or how it is told apart.
8. **The query string.** The delivery crate is never given a query: the
   Worker drops it. So the case is of the end-to-end gate: the same
   document asked with and without a query; the same status, bytes and
   headers.
9. **The last owner.** The promise is about the count of an
   `ON CONFLICT … DO UPDATE … WHERE` that changed nothing.

## Acceptance checks

1. Each row of part D has its check, and each check was seen to fail
   with its planted defect and the words of its last column.
2. With no defect planted, all eight gates hold.
3. `git diff` of the product's sources is empty outside tests, but for
   the function of step 5 if there is one.
4. The notes that this unit makes untrue are gone, and every number on
   those pages that the unit changed — the count of promises of the SQL
   port, for one — is the number that the gates print. The note at
   Q-ENG-9 stays until unit 003-03, and says what is still open.

## Evidence to hand in

For each row: the name of the check, the defect, the command, and the
line of output that shows the failure. The output of the gates on the
commit. The list of changed sentences.

## When to stop and ask

- A check can be made to fail only by a defect other than the one that
  the review planted.
- A claim turns out to be false today: a reference that crosses tenants
  is accepted, a second publication is inserted, a query string changes
  an answer. That is a finding of security: to the architect, and
  nowhere else.
- The fixed form of a schema needs more than a function that reads.
