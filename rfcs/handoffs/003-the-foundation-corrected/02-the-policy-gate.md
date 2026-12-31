# Unit 003-02 — The `policy` gate guards what it says

**RFC.** [RFC 003](../../accepted/003-the-foundation-corrected.md), part
B, the rows of part A's second table that name a `policy` check, and
acceptance criteria 4, 5, 13 and 14.
**Depends on.** 003-01 approved.

## Purpose

The gate held with six kinds of the violation that it guards against in
place, and its self-test did not notice when most parts of two rules
were left out. After this unit each of those is a case that fails, and
the self-test fails for a part of a rule that no case needs.

## Read first

1. RFC 003: finding 3 and 4; part B, rules 1 to 7; the table *What the
   compiler does not hold*.
2. The page *Development* of the book, the table of checks; the page
   *Testing*, *Checking the tests*; decision record 0015.
3. `tools/checks/`: every check, and `selftest.py` whole.
4. The sources that the checks read: the manifests, `workers/*/src`,
   `workers/*/wrangler.jsonc`.

## What changes

`tools/checks/` and its self-test; the table of checks on the page
*Development*; the notes on the page *Testing* that this unit makes
untrue. The checks stay Python without dependencies, for the oldest
Python that the documentation promises.

## What does not change

No Rust source, no manifest, no configuration of a Worker. If a rule
cannot hold on the trunk as it is, that is a question, not a change to
the trunk.

## Steps

1. **Rule 1.** One function that finds the Rust sources of the tree, for
   every check that reads Rust. Refuse a `path` attribute in every form
   that the compiler accepts, a `path` of a target in a manifest,
   `include!`, and a `build.rs`. List the files that may use
   `include_str!` or `include_bytes!`.
2. **Rule 2.** Every `mod tests`, with or without a body. A file is
   exempt as a test only through such a module, or in a crate that the
   check of the layers lists as made for tests.
3. **Rule 3.** Count a name where it follows a point or `::`. Write the
   table of each Worker from the trunk as it is, and put it in the
   review request beside the lines that it counts.
4. **Rule 4.** Any second file whose name begins with `wrangler.`, in
   any letters, anywhere.
5. **The lists of part A that exist already as code**: where `Ports`,
   the SQL port and the bucket port are implemented; that the workspace
   forbids `unsafe` and every crate takes its lints. (Where a session is
   opened, and the pin of the makers' module, come with unit 003-05.)
6. **Rule 5.** Each pattern that forbids becomes a list of pairs; the
   self-test plants each sample through the check itself, not through
   the bare expression.
7. **Rule 6.** The self-test follows its own run. Say in its code what
   counts as a reporting line.
8. **Rule 7.** Run the three scripts of the reading again. Each part
   that they find unnoticed gets its sample or is removed.

9. **A follow-up of unit 003-01: a release lists every version of a
   schema.** The `release` check refuses a release whose changelog
   leaves a migration unlisted, and does the same for no schema: a
   version that is new gets its file from the test, and nothing makes
   its digest be listed when it is released. At a version without a
   suffix, every file of `schemas/` is in the list of released ones, as
   every migration is. With cases of the self-test: a file that is not
   listed at a release fails; the same file between releases does not.

## Acceptance checks

1. Each of patches b to f of finding 3 fails the gate, by a case of the
   self-test. (Patch a is answered by unit 003-05.)
2. Each further form that rules 1, 2 and 4 name has a case, and so has
   each list of step 5: a port that is implemented in a file that is
   not listed, and a crate that does not take the lints of the
   workspace.
3. Leaving out any alternative of a forbidding pattern, or the case of
   any reporting line, fails the self-test.
4. The three scripts of the reading find nothing unnoticed.
5. A release with a schema file that is not listed fails the `release`
   check, and the trunk between releases does not.
6. All eight gates hold on the trunk without any change to a source.

## Evidence to hand in

The table of rule 3. The output of the three scripts, before and after.
The number of cases of the self-test, before and after. For each new
case: what it plants and what is reported.

## When to stop and ask

- A rule as written refuses something that the trunk does today and
  should go on doing.
- A sample can be caught only by weakening another alternative.
- Following the run of the self-test needs something that the oldest
  promised Python does not have.
