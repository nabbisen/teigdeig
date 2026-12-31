# The layout of the bucket

Everything that the public can read lives in one object store: the bucket
of published releases. The studio writes it. The public Worker reads it and
has nothing else. This page is the contract between the two
([decision record 0006](../adr/0006-releases-and-activation.md)).

**Everything in this bucket is public by definition.** None of its formats
has a place for anything private, and nothing private is ever written
there: no draft, no author, no member, no internal note.

## The four kinds of objects

| Object | Key | Written | Replaced |
|---|---|---|---|
| Host binding | `v1/hosts/{hostname}.json` | When a hostname is bound | Never |
| Site pointer | `v1/tenants/{tenant}/sites/{site}/pointer.json` | When the site is created | At every activation — the only object that ever is |
| Manifest | `v1/tenants/{tenant}/sites/{site}/releases/{release}/manifest.json` | By a publication | Never |
| Document | `v1/tenants/{tenant}/blobs/sha256/{digest}` | By a publication | Never |

`v1` is the version of this layout. Every part of a key is an identifier, a
canonical hostname or a digest. None of them can contain a slash or a dot
segment, so a key cannot be made to point outside the prefix of its
tenant.

Every object except a document is JSON and names its own `format`. A reader
refuses a format that it does not know, and refuses an object with a member
that the format does not have.

## Host binding

The copy of a row of the registry: which site answers on a hostname.

```json
{
  "format": "teigdeig.host-binding/1",
  "hostname": "www.example.org",
  "tenant": "ten_01mb3xy3qjf6hx0e8hjz670em7",
  "site": "sit_01mb3xy3qjdd01hnj6k2qa2fmq"
}
```

- The registry is the authority; this object is its copy. It is written
  after the registry's row, only for that row, and only if no object is
  there.
- The hostname inside must be the hostname of the key. A reader that finds
  another one serves nothing.

## Site pointer

The one object that says which release a site serves.

```json
{
  "format": "teigdeig.site-pointer/1",
  "tenant": "ten_01mb3xy3qjf6hx0e8hjz670em7",
  "site": "sit_01mb3xy3qjdd01hnj6k2qa2fmq",
  "generation": 2,
  "active": {
    "release": "rel_01mb3xyks8br70sbs2cd38935b",
    "manifest_sha256": "70896deb16653b7278952f09c1e599b5435f416a23ddbdebe08e0594b036de33",
    "manifest_bytes": 525
  },
  "updated_at_ms": 1798649630514
}
```

- A site gets its pointer when it is created, with `generation` 0 and
  `active` `null`: the site exists and serves nothing.
- After that the pointer is only ever *replaced*, and every replacement is
  conditional: it succeeds only if the object is still the version that the
  writer read. Two writers cannot both win.
- `generation` counts the replacements.
- The pointer names the manifest by its digest and its size. A reader uses
  a manifest only if its bytes have both.
- The tenant and the site inside must be the ones of the key.

## Manifest

The table of contents of a release: every path that the release answers,
and the document for each.

```json
{
  "format": "teigdeig.release-manifest/1",
  "tenant": "ten_01mb3xy3qjf6hx0e8hjz670em7",
  "site": "sit_01mb3xy3qjdd01hnj6k2qa2fmq",
  "release": "rel_01mb3xyks8br70sbs2cd38935b",
  "created_at_ms": 1798649630504,
  "documents": {
    "/content/v0/entries/article/welcome.json": {
      "sha256": "…64 hexadecimal digits…",
      "bytes": 141,
      "content_type": "application/json"
    },
    "/content/v0/index.json": {
      "sha256": "…",
      "bytes": 137,
      "content_type": "application/json"
    }
  }
}
```

- The paths are in alphabetical order, and the same release always gives
  the same bytes, so the digest of a manifest identifies it.
- A path starts with a slash, has at most 512 characters, and consists of
  lower-case letters, digits, `.`, `-` and `_` between slashes. It has no
  empty segment and no segment `.` or `..`.
- `content_type` is one of a fixed list. In 0.1.0 the list has one entry,
  `application/json`. A manifest that names another type cannot be read,
  and nothing of it is served.
- `created_at_ms` is the time at which the publication was requested, so
  that building a release twice gives the same manifest.
- A published release made by teigdeig 0.1.0 has at most 201 documents: 200 entries and the
  index. The fields of its entries have at most 8 MiB together.

## Document

The bytes of one published document, under the digest of those bytes.

- A document that did not change between two releases is the same object,
  stored once.
- Documents are never shared between tenants, even when their bytes are the
  same: the key contains the tenant.
- A document is written with its SHA-256 checksum, which the store verifies
  and records. Before a document is served, its recorded size and checksum
  are compared with the manifest. An object without a recorded checksum was
  not written by a publication and is not served.

## What a reader does

To answer a request for a path on a hostname, the public Worker reads:

1. the host binding of the hostname — none: *not found*;
2. the pointer of the site that the binding names — no release: *not found*;
3. the manifest that the pointer names, and checks its size and digest;
4. the document that the manifest lists for the path — none: *not found* —
   and checks its recorded size and digest.

An object that is missing where it must exist, cannot be read, or does not
match what named it makes the answer *unavailable*. Nothing is served that
could not be verified.

## What a writer may do

| Operation | Who | Rule |
|---|---|---|
| Create a pointer | Creating a site | Only if absent, and before the registry's rows |
| Create a host binding | Binding a hostname | Only if absent, and after the registry's row |
| Create a document or a manifest | A publication | Only if absent; if present, it must be the same bytes |
| Replace a pointer | A publication, in its step *activating* | Only the version that was read; only after verification |

Nothing is deleted in 0.1.0. Objects that a failed publication left behind
cost storage and nothing else; collecting them is scheduled work.
