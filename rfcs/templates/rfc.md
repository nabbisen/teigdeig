# RFC NNN — Title

**Status.** Draft
**Tracks.** The milestone, and the requirements that this RFC serves, by
their identifiers.
**Touches.** Where the work lands: crates, tables, addresses, pages,
documents.

<!--
How to use this form:
- Copy it to rfcs/draft/ or rfcs/proposed/ as NNN-words.md, with the next
  free number.
- Keep every heading. Where a part does not apply, say so in one line.
- Write sentences that can be checked. "Fast" cannot; "answers within one
  request" can.
- Remove these comments.
-->

## Summary

Three or four sentences: what will exist afterwards that does not exist
now, and for whom.

## Why

The problem. What is wrong, missing or risky today, and what it costs to
leave it.

## Scope

**In it.** What this RFC delivers.

**Not in it.** What a reader might expect and will not get, and where it
is planned instead.

## Design

### What a user sees

Addresses, pages, texts, answers and errors: everything that somebody
outside the code can observe. For a page: what it shows, what can be done
on it, and what it says when something fails.

### How it works

Data, states, sequences. For a change that touches two stores: the order
of the steps, and what is true if it stops after each one.

### Security

What data flows where it did not flow before. What can go wrong, and
which check answers it. Whether the threat model changes.

## Alternatives

What else was considered, and why it was not chosen.

## Acceptance criteria

Numbered. Each one can be checked, and says how it is shown: a test, a
gate, a recorded run, a reading.

1. …

## Units

How the work is cut, in which order, and what depends on what.

| Unit | Delivers | Depends on |
|---|---|---|
| NNN-01 | … | — |

## Risks and open questions

What could make this design wrong, and what is not known yet. An open
question says who answers it and what waits for the answer.

## Evidence

Filled in when the work is done: for each acceptance criterion, where the
proof is. Until then: *Not implemented yet.*
