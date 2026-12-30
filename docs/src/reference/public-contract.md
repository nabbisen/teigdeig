# What the public gets

This page describes what anybody can read from a tenant's hostname.

> **Provisional.** The paths and documents below carry `v0` in their names.
> Nothing about them is promised: they exist so that publication and
> delivery are real from end to end. The stable contract is decided before
> 1.0.0, together with the question of what teigdeig's primary output is
> ([decision record 0016](../adr/0016-provisional-public-contract.md)).

## The rules of the public path

1. **The hostname chooses the site**, and nothing else does: no header, no
   part of the path and no query. A hostname that is bound to no site
   serves nothing.
2. **A path is a document of the release or it is nothing.** A path matches
   exactly. Nothing is computed, filtered, sorted or searched when a
   request arrives; what a publication did not produce does not exist.
3. **The query string never selects content.** It is ignored.
4. **`GET` and `HEAD` only.**
5. **The answer never depends on who asks.** The public path reads no
   cookie and no credential.
6. **A document is exactly what was published**, byte for byte. Before a
   document is sent, its size and its digest are compared with what the
   release recorded.

## Documents

### The index

```
GET /content/v0/index.json
```

Lists the entries of the release that the site serves, in the order of
their paths.

```json
{
  "format": "teigdeig.content-index/0",
  "entries": [
    {
      "schema": "article",
      "slug": "welcome",
      "path": "/content/v0/entries/article/welcome.json"
    }
  ]
}
```

A site that published a release without entries has an index with an empty
list. A site that never published has no index: the answer is 404.

### An entry

```
GET /content/v0/entries/{schema}/{slug}.json
```

```json
{
  "format": "teigdeig.content-entry/0",
  "schema": "article",
  "schema_version": 1,
  "slug": "welcome",
  "fields": {
    "body": "This entry was published by the demo.",
    "title": "Welcome"
  }
}
```

`fields` holds the fields of the entry as its schema defines them, with
their names in alphabetical order. A field that the entry does not have is
absent; it is never `null`.

A document contains what its author meant to publish and nothing else.
There is no internal identifier, no author, no revision number and no time
of editing in it.

Every document names its own `format`. A reader should check it, and
should not assume that a later format can be read as this one.

## Answers

| Status | When | Body |
|---|---|---|
| 200 | The path is a document of the release that the site serves | The document |
| 304 | The request carries `If-None-Match` with the document's validator | None |
| 404 | The hostname is not bound, the site has no release, or the release has no such path | A problem document |
| 405 | The method is neither `GET` nor `HEAD` | A problem document, with `Allow: GET, HEAD` |
| 503 | The store cannot be read, or what it holds is not what was published | A problem document, with `Retry-After` |

The three cases of 404 are one answer with one body. A stranger cannot tell
from it whether a hostname is unknown, bound and empty, or serving
something else.

503 means that teigdeig would rather serve nothing than something that it
could not verify.

Answers that are not documents are *problem details*
([RFC 9457](https://www.rfc-editor.org/rfc/rfc9457)) of the type
`application/problem+json`:

```json
{"type":"urn:teigdeig:problem:not-found","title":"Not found","status":404}
```

## Headers of a document

| Header | Value | Why |
|---|---|---|
| `Content-Type` | `application/json` | The only type that a release of 0.1.0 can contain |
| `Content-Length` | The size of the document | |
| `ETag` | The SHA-256 digest of the document, in quotes | The document changes exactly when its digest does |
| `Cache-Control` | `no-cache` | A copy may be kept, and must be checked before it is used: a path gets another document when the site publishes |
| `Access-Control-Allow-Origin` | `*` | Anyone may read, from any origin; safe because of rule 5 |
| `Access-Control-Expose-Headers` | `ETag, Retry-After` | A script of another origin can read the validator, and how long to wait when the site is unavailable |
| `X-Content-Type-Options` | `nosniff` | The type is the one that is stated |
| `Content-Security-Policy` | `default-src 'none'; frame-ancestors 'none'` | The public path serves data, never a page |
| `Referrer-Policy` | `no-referrer` | |

A `HEAD` request is answered like a `GET`, with the same headers and
without the body. The last five headers are on every answer, also on one
that is not a document.

## Checking a copy

Send the validator back to find out whether a document changed:

```sh
curl -i -H "Host: demo.localhost" \
  -H 'If-None-Match: "…the ETag of your copy…"' \
  $TEIGDEIG_URL/content/v0/index.json
```

The answer is 304 without a body while the site serves the same document,
and 200 with the new document after a publication changed it.

A browser's own cache does this by itself, on every request, because of
`Cache-Control: no-cache`: a page needs to do nothing. A script on another
origin that sets `If-None-Match` itself makes the browser ask first, with
a preflight request (`OPTIONS`), which `v0` does not answer; such a script
compares the `ETag` of the answer with the one that it kept instead.

## What does not exist

Lists with filters, sorting, pagination, search, references between
entries that are resolved for the reader, languages, media and web pages.
Each of them is either a decision that has not been made or work that is
scheduled; see [the roadmap](../project/roadmap.md) and [the open
decisions](../requirements/open-decisions.md).
