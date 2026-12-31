# 0002 — The architect builds the foundation

**Status.** Accepted

## Context

The project divides its work between two roles. The architect defines
requirements, architecture, RFCs and handoffs, and reviews. The development
team implements, tests and reports. The architect does not normally write
the product's code.

At the start there is nothing for a handoff to point at: no crate, no
convention, no gate, no example of how this project writes a test. A
handoff that had to describe all of that in words would be longer than the
code, and the first unit would decide by accident what every later unit
copies.

The assignment of the project's start asked the architect for the project
structure, the architecture, the development foundations and an
appropriate first implementation.

## Decision

1. The architect builds milestone 0.1.0, the foundation, described by
   RFC 001, "Foundation and walking skeleton" (see [the RFC index][rfcs]):
   one path through every layer, the tools and the gates.
2. The foundation is the example. Where a later handoff says "as the
   existing code does", it means this code.
3. From the milestone after the foundation on, product code is written by the development
   team from handoffs. The architect changes product code only for a
   narrow analysis or an emergency that the owner has authorized.
4. The foundation gets the same scrutiny as any unit: the gates, the
   record of what was tried in [the validation page](../design/validation.md),
   and the owner's review before the release.

## Alternatives

- **Hand the foundation over as the first unit.** The first unit would
  carry every unresolved convention, and the reviewer would be judging
  conventions that nobody had decided.
- **Design documents only, no code.** The assignment asked for more, and a
  design that has not been run has not been checked.

## Consequences

- The development team starts from working code with tests, not from an
  empty repository.
- The architect has written code that the architect also reviews. The
  gates, the validation record and the owner's review stand in for the
  second pair of eyes; the first task of the development team is to read
  the foundation as the one who has to build on it, and to report what
  does not hold.

## Revisit when

Never for 0.1.0. A later milestone that needs the same exception needs the
owner's word and a record of its own.

[rfcs]: https://github.com/nabbisen/teigdeig/blob/main/rfcs/README.md
