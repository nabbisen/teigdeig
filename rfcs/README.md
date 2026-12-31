# RFCs

An RFC describes one piece of work before it is done: the problem, the
design, what was considered instead, and how we will know that it is
done. When the work is released, the RFC stays as its record.

The rules for this folder are an RFC themselves:
[RFC 000](./done/000-rfc-lifecycle-policy.md). This page is the index, and
says how teigdeig applies those rules.

## Index

### Accepted

The design is settled; work may start, or is under way.

| ID | Title | Milestone |
|----|-------|-----------|
| 002 | [The studio's first pages](./accepted/002-the-studios-first-pages.md) | *The studio's first pages*. Accepted on 2026-12-31. No unit is handed over yet |

### Proposed

Open for review. Nobody builds these yet.

| ID | Title | Milestone |
|----|-------|-----------|
| 003 | [The foundation, corrected](./proposed/003-the-foundation-corrected.md) | *The foundation, corrected*. Proposed on 2026-12-31, after the development team's reading of the foundation. It changes how a security boundary is held, and waits for the owner |

### Implemented

| ID | Title | Shipped in |
|----|-------|------------|
| 000 | [RFC lifecycle policy](./done/000-rfc-lifecycle-policy.md) | Adopted at the start of the project |
| 001 | [Foundation and walking skeleton](./done/001-foundation-and-walking-skeleton.md) | 0.1.0. Its [handoff](./handoffs/001-foundation-and-walking-skeleton/README.md) has one unit that follows the release: a reading of the foundation by the development team, done on 2026-12-31 |

### Archive

Nothing has been withdrawn or superseded.

## How teigdeig applies the policy

- **Five folders.** `draft/`, `proposed/`, `accepted/`, `done/` and
  `archive/`. Designing and implementing are done by different roles here,
  so "accepted" is an event of its own. A folder exists once it has
  something in it.
- **The folder is the state**, and the line `**Status.**` in the file says
  the same: `Draft`, `Proposed`, `Accepted`, `Implemented (0.1.0)`,
  `Withdrawn — reason`, `Superseded by RFC NNN`.
- **A version is written without a letter in front**: `Implemented
  (0.1.0)`. That is also how the project's tags are named.
- **Who moves an RFC.** The architect. The owner's word is needed first
  where an RFC changes a goal of the project, a security boundary, a
  promise of compatibility or a major choice of technology.
- **An RFC moves to `done/` in the change that prepares its release**,
  together with this index.
- **Numbers** are given when a file is created, and never reused.
- **The `policy` gate checks this folder**: that every RFC is in the folder
  of its status, is numbered once, is named and titled in the fixed form,
  is in this index, and that links lead somewhere.

## Handoffs

A handoff says how to implement and verify an RFC. It lives in
`handoffs/NNN-slug/`, named like its RFC, and has no state of its own.

- `README.md` is the entry point: the units, where each stands, what holds
  for every unit, and when to stop and ask.
- Each unit has a file, numbered in the order of the work.

A handoff never overrides its RFC. If the two disagree, the RFC is right,
and the disagreement is a question to the architect.

## Templates

| For | Form |
|---|---|
| An RFC | [`templates/rfc.md`](./templates/rfc.md) |
| A unit of a handoff | [`templates/unit.md`](./templates/unit.md) |
| A review request | [`templates/review-request.md`](./templates/review-request.md) |
| A review | [`templates/review.md`](./templates/review.md) |

## Where the rest is

- The order of the work: `ROADMAP.md`.
- How an RFC becomes units, reviews and a release: the page *How the
  project works* in the book (`docs/src/project/process.md`).
- Decisions that shape the architecture, which outlive any single RFC: the
  decision records (`docs/src/adr/`).
