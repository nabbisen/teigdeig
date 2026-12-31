# Handoff for RFC 001 — Foundation and walking skeleton

**RFC.** [RFC 001](../../done/001-foundation-and-walking-skeleton.md)

The foundation was built by the architect. What it hands over to the
development team is not work to implement but something to **read, run
and try to break**: the foundation has been reviewed by its author and by
automated readers, and never by somebody who has to build on it.

## The units

| Unit | Title | State |
|---|---|---|
| [001-01](./01-reading-the-foundation.md) | Reading the foundation | Approved, with follow-ups, on 2026-12-31. What it found is corrected by [RFC 003](../../accepted/003-the-foundation-corrected.md), which has a [handoff](../003-the-foundation-corrected/README.md) of its own |

The state of a unit is one of: *Not started*, *In work*, *In review*,
*Approved*. The architect changes it, with the outcome of each review.

## What holds for every unit

1. **The RFC is the authority.** Where this handoff and the RFC disagree,
   the RFC is right, and the disagreement is a question.
2. **One unit at a time**, in the order of the table, started when the
   owner says so.
3. **Change only what the unit names.** Unit 001-01 changes nothing in the
   repository at all.
4. **Never switch a check off.** Where a lint, a test or a gate stands in
   the way, that is a finding or a question.
5. **Heavy commands go through the guard.** The gates call it themselves;
   see the page *Development* in the book.
6. **Nothing is deployed**, no account is signed in to, and nothing is
   installed outside the working copy.
7. **Report what was run and what was not.** A step that failed is a
   result to write down.

## When to stop and ask

Stop the part of the work that is affected, and ask the architect, when:

- a sentence of the RFC, the handoff or the book cannot be true together
  with another one, or with the code;
- doing what a unit says would cross one of the boundaries of the design:
  between tenants, between private and public, or the direction of
  dependency between the crates;
- a gate fails on a clean copy of `main`;
- something looks like a problem of security. Describe it to the architect
  and nowhere else.

Go on with what does not depend on the answer.
