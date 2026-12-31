# Unit 003-03 — An example that must not compile names its error

**RFC.** [RFC 003](../../accepted/003-the-foundation-corrected.md), part
C and acceptance criteria 6, 13 and 14.
**Depends on.** 003-02 approved.

## Purpose

The three examples that must not compile pass today when they fail for
any reason at all. After this unit each is a file that names the error
which must refuse it, and a step of the `test` gate fails when the
compiler refuses it for another reason, or not at all.

## Read first

1. RFC 003: finding 5; part C.
2. The three examples: in `crates/app/src/ports.rs` (two) and
   `crates/app/src/tenant_data.rs`.
3. `tools/gate.py`, the gate `test`; `tools/tooling.py`; decision record
   0015; the check of the layers and the manifest of the test kit.

## What changes

- `crates/testkit`: a feature that nothing switches on; one example for
  each thing that must not compile, each with a line in the manifest
  that requires that feature.
- A tool of the `test` gate, in Python without dependencies, with cases
  of its own.
- `tools/checks`: an example that has to implement a port is a file
  where a port may be implemented, and the list of unit 003-02 says so.
- The three examples in the documentation of `teigdeig-app` become
  ordinary text that points to the files.
- Decision record 0015 is the architect's: say in the review request
  what its table should say of the new step.
- The page *Testing*: the note about the error that is not checked.

## What does not change

What the three examples show. No code of the product.

## Steps

1. A file begins with the code that it expects and a phrase of the
   message, and marks each line where an error may stand.
2. The step checks each example with the feature, reads the compiler's
   messages as data, and fails unless: the example is refused; and every
   error that is reported has the code, the phrase, and a marked line.
   The compiler's closing line, which counts the errors and has no code,
   is not an error of the example.
3. Show that no other gate compiles an example: `lint`, `test` without
   the step, `docs`, `wasm`, `deny`.
4. Cases of the step itself: an example that compiles; one that fails
   with another code; one that fails on a line that is not marked; one
   that fails twice, once rightly.

## Acceptance checks

1. The three examples are refused with the codes that the reading
   reported for them, and the step says so.
2. Each case of step 4 fails the step.
3. With the feature off, no gate compiles an example.
4. All eight gates hold.

## Evidence to hand in

The output of the step. For each of the three patches of finding 5: the
step's failure. The commands of step 3 and their output.

## When to stop and ask

- The compiler reports an error of an example without a code, or with
  two codes.
- Keeping the examples out of the other gates needs more than the line
  in the manifest.
