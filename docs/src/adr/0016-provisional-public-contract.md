# 0016 — The first public contract is small, static and provisional

**Status.** Accepted

## Context

What the public receives from a tenant's hostname is the product's most
visible contract, and the one that is hardest to change once others build
on it.

What that contract should be is not decided. The materials that the
project started from describe a headless service that delivers content as
data, and leave open whether teigdeig also renders sites. The first
customer segment, which would settle it, is not chosen
([the open decisions](../requirements/open-decisions.md)).

The foundation needs something real to publish and to serve, so that
releases, activation and delivery are exercised from end to end. It must
not pretend to be the final contract.

## Decision

1. **A release is a set of static documents.** Its manifest maps an exact
   path to one document. The public path does not compute, filter, sort
   or search. What a publication did not produce does not exist.
2. **In 0.1.0 a publication produces JSON documents under
   `/content/v0/`**:

   | Path | Document |
   |---|---|
   | `/content/v0/index.json` | The list of the entries of the release |
   | `/content/v0/entries/{schema}/{slug}.json` | One entry |

   `v0` says that nothing about these paths or documents is promised. Each
   document names its own format, so that a reader can tell.
3. **A document contains what its author meant to publish and nothing
   else.** No internal identifier, no author, no revision number and no
   time of editing is part of a public document.
4. **Building is deterministic.** The same frozen inputs give the same
   bytes. An entry that did not change between two releases is the same
   document, stored once.
5. **The public path answers `GET` and `HEAD` and nothing else.** A path
   matches exactly or not at all. The query string never selects content.
6. **The Worker serves only the content types on a list in the core.**
   Today the list has one entry, `application/json`. A manifest that
   names another type is not served.
7. **Anyone may read, from anywhere.** Every answer carries
   `Access-Control-Allow-Origin: *`, and names the two headers that a
   script of another origin needs and would not see otherwise: the
   validator of a document and the time to wait when a site is
   unavailable. This is safe because the public path has no notion of a
   caller: it never reads a cookie or a credential, and its answer never
   depends on who asks. No answer allows credentials, and no question
   before a request (`OPTIONS`) is answered: reading needs none.
8. **Every answer that is not a document is the same answer.** An unknown
   hostname, a site without a release and a path that the release does
   not have are one 404 with one body.
9. **The stable contract is decided before 1.0.0**, together with the
   primary output of the product, by an RFC. It will be served beside
   `v0` for a stated time, not in its place.

## Alternatives

- **Design the real delivery API now.** Queries, pagination, references
  resolved on request, localisation. Every one of them depends on
  decisions that are open, and each would be a promise.
- **Render HTML sites now.** Themes and templates are a product of their
  own. The release format already allows documents of any type; adding
  HTML is a decision about the product, not about the architecture.
- **Serve the manifest itself as the index.** It contains internal
  identifiers and is a format of the system, not of the product.

## Consequences

- The whole chain is real: what is served is exactly what was published,
  byte for byte, and can be checked against the manifest.
- A consumer of `v0` will have to change. That is said in the path and
  in the documentation.
- Listing, filtering and search do not exist. When they are decided, they
  are either built at publication time, as documents, or designed as a
  separate public service under [0005](0005-planes-and-workers.md).

## Revisit when

The owner decides the first customer segment and the primary output.
