# 0004 — teigdeig owns its content core; no third-party CMS inside

**Status.** Accepted

## Context

The materials that the project started from proposed to evaluate existing
content management systems as the authoring layer, SonicJS and Payload
above all, and to build a publication step beside the one chosen. They
also named a small authoring layer of our own as a valid alternative, and
selected nothing.

What teigdeig promises is specific:

1. A tenant is a boundary of ownership and security. Nothing crosses it by
   mistake.
2. Nothing is public unless a publication made it public, and a
   publication is all or nothing.
3. A tenant can take its content away in a documented format.

Each of the three is a property of the data model and of the write path.
A content management system brings its own data model and its own write
path:

- Tenancy in such a system is an added field and a filter on queries. It
  holds where the filter is applied, and has to be proved again for every
  feature, every plug-in and every update of the system.
- The release — immutable, verified, activated by one step — exists in
  neither candidate. It would be built beside the system, reading the
  system's internal tables, and it would break when they change.
- Export in a documented format would mean translating out of a schema
  that we do not control.
- Both candidates are TypeScript applications with large dependency
  trees. One of them runs on Workers through an adapter for a web
  framework, near the platform's limits for size and memory.

The description of the repository says what the project is: a cloud-native
CMS supporting multi-tenancy. The content core is the product, not a
component to buy.

## Decision

1. teigdeig implements its own content model, authoring operations and
   publication. No third-party CMS is part of the system.
2. The content model starts deliberately small — typed entries with
   immutable revisions, validated against a versioned schema — and grows
   by RFC, driven by decided use cases.
3. The authoring interface is ours as well. Its technology is decided in
   the RFC that introduces it.
4. Existing systems remain a source of ideas and a target for import and
   export, never a dependency of the core.

## Alternatives

- **SonicJS as the authoring layer.** Made for Workers, D1 and R2, and
  permissively licensed. Rejected for the reasons above: tenancy would be
  ours to retrofit and to prove, the release would live outside it, and it
  is a second language and ecosystem.
- **Payload with its multi-tenant plug-in.** A rich editor. Rejected for
  the same reasons, more strongly: a heavier runtime on Workers, and
  isolation that rests on a plug-in's filters.
- **A hosted CMS.** A second vendor between a tenant and its content,
  with its own tenancy, cost and data location.

## Consequences

- Isolation, publication and export are designed once, in one model, and
  can be tested as properties of that model.
- We build the editor: forms, validation, and later rich text and media.
  This is the largest cost of the decision. It is bounded by keeping the
  first content model small and by rendering the interface on the server.
- Features that a mature CMS has on its first day arrive here one RFC at a
  time. The roadmap orders them; the non-goals keep the list honest.

## Revisit when

The owner decides on a first use case whose editing needs — for example
collaborative rich text, or a page builder — are so large that building
them would take more than the rest of the product. Then the question is
which editing *component* to embed, behind our model; not which system to
hand the model to.
