# Unit 003-07 — A pointer that cannot be read; two answers; the development key

**RFC.** [RFC 003](../../accepted/003-the-foundation-corrected.md), *What
a user sees*, part F, *Limits that remain*, and acceptance criteria 10
to 14.
**Depends on.** 003-06 approved (by the order of the work only).

## Purpose

Three small things that a user of the interface or of the tools can
see. A publication of a site whose pointer cannot be read ends as
failed and says what is true, and the overview of its tenant answers.
Two answers of the interface are what the reference says. And no tool
prints the development key.

## Read first

1. RFC 003: *What a user sees*; part F, with the paragraph on what the
   early read may and may not decide; *Limits that remain*.
2. The page *Publication* of the book: the states, *A publication fails
   before activation only*, *Activation*, the limits.
3. `crates/app/src/publishing.rs`, `control.rs`, `error.rs`;
   `crates/api/src/problem.rs`, `view.rs`, `body.rs`, `handlers.rs`.
4. The reference of the development interface; the quick start.
5. `tools/dev.py`, `tools/serve.mjs`, `tools/runtime.py`, `tools/e2e.py`.

## What changes

- **The pointer.** Verification reads the pointer, for both kinds of
  publication. A new failure code, `pointer-unusable`, with its own
  answer. The overview says for each site what it serves:
  `nothing-yet`, `release` or `unknown`. The sentence that refuses to
  give up a publication in activation.
- **The interface.** A declared length that does not fit is answered
  413. The query is checked before "no body" on every address.
- **The key.** The tool that starts the runtime makes the key and hands
  it over; neither tool prints it; the file, as the RFC describes it;
  the ignore rule; a case of the `policy` gate.
- The reference, the quick start, and the limits on the page
  *Publication*, which name what stays.

## What does not change

The order of activation: read the pointer, confirm the state, replace on
condition. The early read decides nothing but whether to fail early. No
publication that has begun to activate can end as failed. Nothing
writes a pointer anew.

## Steps

1. **The pointer.** A pointer that is missing, cannot be read, or names
   another site is a fact, and fails the publication. A bucket that does
   not answer is not: the publication stays in verification. Run the
   tests of a delayed writer again, with their planted defects.
2. The answer of `pointer-unusable` says: the pointer is missing or
   cannot be read; the publication changed nothing; the public gets no
   answer for this site until the operator has written the pointer
   again; publishing again fails the same way. It does not say that the
   site serves anything.
3. The overview. With `unknown`, the release and the generation are
   `null`, and the reference says what `null` means then.
4. The two answers of the interface, each with a native test.
5. **The key.** One folder at the root of the working copy, named in
   the ignore rule, holds one file for each port. If the folder is a
   link, or the name of the file holds anything but a regular file or a
   link, the tool stops and removes nothing. What had the name is
   unlinked, never followed and never removed as a tree. The file is
   created exclusively, without following a link, for its user only. It
   is written only for a key that the tool made, and unlinked at the
   stop if it still holds this run's key. The tools that read the key
   of a run — the end-to-end gate among them — get it from the tool
   that made it, not from what the runtime prints. For a key that the user gave, the tool says only that the
   variable must be set to it.
6. The quick start: the line that reads the key from the file; that the
   page needs `curl` and a POSIX shell; that whatever shows a request in
   full shows the key.
7. A case of the end-to-end gate that damages a pointer; one that runs
   the tool and looks at what it printed and at the file.

## Acceptance checks

1. Criterion 11 of the RFC, each part by a test; the test of the answer
   fails when the old sentence is put back.
2. Criterion 10, by native tests.
3. Criterion 12: the key, as the file holds it, and any sixteen
   characters of it in a row, stand nowhere in what either tool prints;
   the mode of the file; that it is gone after the stop; the ignore
   rule.
4. The quick start, walked once as a reader, shows no key.
5. All eight gates hold.

## Evidence to hand in

The planted defects. The output of the two new cases of the end-to-end
gate. What the tool prints, whole. The changed sentences of the
reference and the quick start.

## When to stop and ask

- The early read would change what a delayed writer can do, or a test
  of a delayed writer has to change what it asserts.
- The overview cannot say `unknown` without changing a member that the
  reference already describes.
- The file cannot be made as described on a system that the project is
  developed on.
