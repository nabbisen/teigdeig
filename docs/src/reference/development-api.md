# The studio's interface for development

The studio is where a tenant's members and the platform's operators work.
In 0.1.0 it is an HTTP interface that speaks JSON, under the prefix `/v0`.
The pages that people will use are built on the same operations in the
next milestone.

> **Provisional, and for development only.** `v0` promises nothing. The
> sign-in below proves nothing about who is calling, and it exists only in
> an environment that calls itself `development`
> ([decision record 0014](../adr/0014-development-sign-in.md)).

## Conventions

### Where the studio answers

The studio answers on the hostnames that its configuration names, and on no
other. In the local runtime that is `studio.localhost`. On every other
hostname a request reaches the public path, which knows nothing of `/v0`.

### Signing in

Every request carries two headers:

```
Authorization: Bearer <development key>
Teigdeig-Principal: prn_…
```

The key is the one that the local runtime printed when it started. The
second header names the principal that the request acts for. Whoever holds
the key can act for any principal: that is what makes this a tool for
development.

One principal is *the operator*, named by the configuration. Everybody else
must be a principal that the operator created.

### Requests

- Identifiers have one spelling: a prefix, an underscore and 26 lower-case
  characters, such as `ten_01mb3x9vyb3g4j5km1yjy4y5zp`. An address with an
  identifier that is spelled otherwise names nothing.
- Addresses have no trailing slash and take no query, except where a query
  is listed below.
- A body is sent as `Content-Type: application/json` with a
  `Content-Length`, and has at most 1 MiB (1,048,576 bytes). An address
  that takes no body is sent none.

### What is wrong with a body: 400 or 422

A body is refused in one of two ways, and the difference tells a program
what to do.

- **400 `invalid-request`** when the body is not one JSON object, or when
  an object in it has a member twice. Nothing can be said about such a
  body member by member, so nothing is: the answer is always the same
  sentence. A member that is there twice is refused because two readers
  could take two different values from it.
- **422 `invalid-input`** for everything about the members. A member that
  the address needs and that is missing, a member that the address does not
  know, a value of the wrong kind, a value that is not acceptable: each is
  named in `problems`, by the name of its member, and all of them at once.

  ```json
  {
    "type": "urn:teigdeig:problem:invalid-input",
    "title": "Invalid input",
    "status": 422,
    "detail": "One or more values are not acceptable. See the member problems.",
    "problems": {
      "fields.body": "the field is required",
      "nmae": "there is no such member",
      "slug": "the member is missing"
    }
  }
  ```

An unknown member is refused, not ignored: a misspelled name cannot pass
for a value that was left out.

### Answers

- Success is 200, or 201 where the request made something. A 201 carries
  `Location`, the address of what was made. The body is JSON.
- Times are text in RFC 3339, in UTC: `2026-12-30T16:53:34.066Z`.
- **A list says whether it is complete.** A list that can grow is cut at
  200 items, and beside every such member `name` there is a member
  `name_complete`: `true` when the list is everything there is, `false`
  when there is more than was sent. A program never has to guess whether
  200 items are all of them. Paging comes with the pages of the studio;
  until then a list that is not complete cannot be read further.
- A refusal is a *problem document*
  ([RFC 9457](https://www.rfc-editor.org/rfc/rfc9457)) of the type
  `application/problem+json`. Its member `type` identifies the kind of
  problem and is what a program should look at:

  ```json
  {
    "type": "urn:teigdeig:problem:forbidden",
    "title": "Forbidden",
    "status": 403,
    "detail": "Your role in this tenant does not include the permission content.mark-ready.",
    "permission": "content.mark-ready"
  }
  ```

- No answer of the studio may be stored: every answer carries
  `Cache-Control: no-store`.

### The order of the checks

A request is checked in this order, and the first check that fails
answers:

1. Is the hostname the studio's? Otherwise 404.
2. Does the request sign in? Otherwise 401, or 503 outside development.
3. Is the path an address? Otherwise 404. Does the address answer to the
   method? Otherwise 405, with `Allow`.
4. May the caller use the address? For an address of the operator: is the
   caller the operator? Otherwise 403. For an address of a tenant: is the
   caller a member? Otherwise 404. Does the member's role have the
   permission of the address? Otherwise 403.
5. Are the query and the headers what the address takes? Otherwise 400.
6. Is the body announced as JSON, with a length that is allowed? Otherwise
   415, 411 or 413. Only now is the body read.
7. Is the body one JSON object? Otherwise 400. Are its members the ones
   that the address takes, each of the right kind? Otherwise 422.
8. The operation itself: are the values acceptable (422), and does the
   state of things allow the request (409)?

Two consequences are deliberate. Whoever may not use an address is told so
before anything else of the request is looked at: somebody who is not a
member of a tenant gets the same 404 for everything under it, whether the
tenant exists or not and whatever they sent, and a member without the
permission learns nothing about what a request with the permission would
have been told. And the body of a request is not read before step 6: a
request that will be refused costs nothing to refuse.

### Not found, or forbidden?

- **404** for a tenant that the caller is not a member of, and for anything
  inside it. It is the same answer as for a tenant that does not exist.
- **403** `forbidden` for a member whose role does not include the
  permission. The answer names the permission. A member already knows that
  the tenant exists, so nothing is given away.
- **403** `tenant-suspended` for a change to a suspended tenant. Reading
  still works.
- **403** `operator-required` for an operator's address, asked by somebody
  else.

## For everybody who signed in

### `GET /v0/me`

Who the request acts for, and the tenants that the principal is a member
of.

```json
{
  "principal": "prn_01mb3xy3qf97ggpnxajd5zf02a",
  "operator": false,
  "tenants": [
    { "id": "ten_…", "slug": "demo", "name": "Demo", "state": "active", "role": "owner" }
  ],
  "tenants_complete": true
}
```

### `GET /v0/schemas`

The kinds of content that exist. In 0.1.0 they are a fixed starter pack,
the same for every tenant: `article` and `event`.

```json
{
  "schemas": [
    {
      "id": "article",
      "version": 1,
      "fields": [
        { "name": "title", "kind": "text", "required": true, "max_chars": 200, "multiline": false },
        { "name": "summary", "kind": "text", "required": false, "max_chars": 500, "multiline": false },
        { "name": "body", "kind": "text", "required": true, "max_chars": 60000, "multiline": true }
      ]
    }
  ]
}
```

A field is of the kind `text` (with `max_chars` and `multiline`),
`integer` (with `min` and `max`) or `boolean`. What a text may contain is
on the page about [content](../design/content.md).

## For the operator

An operator creates principals and tenants and binds hostnames. An operator
is not a member of any tenant and has no permission on content: the
addresses of a tenant answer an operator with 404.

### `POST /v0/principals`

```json
{ "display_name": "Ada" }
```

Answers 201 with `{ "id", "display_name", "created_at" }`. A name has 1 to
100 characters.

### `POST /v0/tenants`

```json
{ "slug": "north", "name": "North Bakery", "owner": "prn_…" }
```

Creates a tenant, its first site (with the slug `main`), and the
membership of its first owner. Answers 201 with `Location` and:

```json
{
  "tenant": { "id": "ten_…", "slug": "north", "name": "North Bakery", "state": "active", "created_at": "…" },
  "site": { "id": "sit_…", "slug": "main", "name": "North Bakery", "created_at": "…" }
}
```

A slug has 1 to 63 characters: lower-case letters, digits, and single
hyphens between them. Refusals: 422 `invalid-input` (`slug`, `name`,
`owner`); 409 `tenant-slug-taken`, whose member `tenant` names the tenant
that has the slug.

### `PUT /v0/hostnames/{hostname}`

```json
{ "tenant": "ten_…", "site": "sit_…" }
```

Binds a hostname to a site. Answers 200 with
`{ "hostname", "tenant", "site" }`. Binding the same hostname to the same
site again changes nothing and answers 200.

The hostname is written in its canonical spelling: lower case, no trailing
dot, no port. What stands in the address is a value like the members of
the body, and is refused like one, as the member `hostname` of a 422
`invalid-input`: when it is no hostname; when it is one in another
spelling, in which case the answer says how it must be written; and when
it is reserved for the platform. The same answer names `site` when the
tenant has no such site. 409 `hostname-taken` when the hostname belongs to
another site.

A binding cannot be removed in 0.1.0
([decision record 0012](../adr/0012-hostnames.md)).

## For the members of a tenant

Each address names the permission that it needs. The roles of 0.1.0, which
are provisional, have these permissions:

| Permission | owner | editor | publisher | viewer |
|---|:-:|:-:|:-:|:-:|
| `tenant.read` | ✓ | ✓ | ✓ | ✓ |
| `members.read` | ✓ | | | |
| `members.manage` | ✓ | | | |
| `content.read` | ✓ | ✓ | ✓ | ✓ |
| `content.write` | ✓ | ✓ | | |
| `content.mark-ready` | ✓ | | ✓ | |
| `publication.read` | ✓ | ✓ | ✓ | ✓ |
| `publication.request` | ✓ | | ✓ | |

An editor writes and does not decide what is published. A publisher
decides and publishes, and does not write.

### `GET /v0/tenants/{tenant}` — `tenant.read`

The tenant, the caller's role and permissions, and the sites with what
they serve.

```json
{
  "tenant": { "id": "ten_…", "slug": "demo", "name": "Demo", "state": "active", "created_at": "…" },
  "role": "owner",
  "permissions": ["tenant.read", "members.read", "…"],
  "sites": [
    {
      "id": "sit_…", "slug": "main", "name": "Demo", "created_at": "…",
      "hostnames": ["demo.localhost"],
      "hostnames_complete": true,
      "generation": 1,
      "active_release": "rel_…"
    }
  ],
  "sites_complete": true
}
```

`permissions` are the ones that work at this moment, not the ones of the
role: while the tenant is suspended, the list has no permission that
changes anything. A page can show exactly the actions that the list names.

`active_release` is the release that the site serves, or `null` before the
first publication. `generation` counts how often that changed.

### `GET /v0/tenants/{tenant}/members` — `members.read`

`{ "members": [ { "principal": "prn_…", "role": "owner" } ], "members_complete": true }`

### `PUT /v0/tenants/{tenant}/members/{principal}` — `members.manage`

```json
{ "role": "editor" }
```

Makes the principal a member with this role, or changes the role of a
member. Answers 200 with `{ "principal", "role" }`. Refusals: 422
`invalid-input` (`role`, `principal`), 409 `last-owner` when the change
would leave the tenant without an owner.

A member cannot be removed in 0.1.0.

### `GET /v0/tenants/{tenant}/entries` — `content.read`

`{ "entries": [ … ], "entries_complete": true }`, the entry that was
created last first, each as below without its revision.

### `POST /v0/tenants/{tenant}/entries` — `content.write`

```json
{
  "schema": "article",
  "slug": "bread",
  "fields": { "title": "Bread", "body": "Flour.\nWater." }
}
```

Creates an entry with its first revision. Answers 201 with `Location`
and:

```json
{
  "entry": {
    "id": "ent_…", "schema": "article", "slug": "bread",
    "head_revision": 1, "ready_revision": null,
    "created_at": "…", "updated_at": "…"
  },
  "revision": {
    "number": 1, "schema_version": 1,
    "fields": { "body": "Flour.\nWater.", "title": "Bread" },
    "author": "prn_…", "created_at": "…"
  }
}
```

The fields are checked against the newest version of the schema, strictly:
a field that the schema does not name is refused, and so is a value of the
wrong kind. Every problem is reported at once, by the name of its member
(`fields.title`, `fields.body`, …), as shown above.

Other refusals: 422 for `schema` and `slug`; 409 `entry-slug-taken` when
the tenant has an entry of this schema with this slug.

### `GET /v0/tenants/{tenant}/entries/{entry}` — `content.read`

The entry with its newest revision, in the shape above. With the query
`?revision=N`, the entry with that revision.

### `POST /v0/tenants/{tenant}/entries/{entry}/revisions` — `content.write`

```json
{ "based_on": 1, "fields": { "title": "Rye bread", "body": "Rye." } }
```

Saves a new revision. `based_on` is the number of the revision that the
writer was looking at. Answers 201 with the entry and **the revision that
this request wrote**, and with its address in `Location`.

- If the entry has moved on since `based_on`, nothing is saved, and the
  answer is 409 `revision-moved` with the member `head_revision`.
- If `based_on` is no revision that the entry has — 0, or a number beyond
  its newest — the answer is 422 `invalid-input` naming `based_on`: such a
  request is wrong, however often it is repeated, and is not told that
  somebody else was faster.
- Everything that is wrong with the request is said in one answer: a
  `based_on` that is no revision and fields that are not acceptable are
  named together. A conflict is only reported for a request that is
  otherwise right.

A revision never changes after it was saved. Saving does not change what
is published, and does not change which revision is marked ready.

### `PUT /v0/tenants/{tenant}/entries/{entry}/ready` — `content.mark-ready`

```json
{ "revision": 2 }
```

Decides which revision of the entry the next release contains. With
`{ "revision": null }`, the next release contains nothing of the entry.
Answers 200 with the entry.

Marking changes nothing that is public. The next publication does.

### `POST /v0/tenants/{tenant}/sites/{site}/publications` — `publication.request`

Changes what the site serves. The request needs the header

```
Idempotency-Key: <1 to 64 letters, digits, hyphens or underscores>
```

and one of two bodies:

```json
{ "kind": "publish" }
```

builds a release from the revisions that are marked ready *at this
moment*, verifies it, and makes it the release that the site serves.

```json
{ "kind": "reactivate", "release": "rel_…" }
```

serves an earlier release of the same site again.

**The status says how it ended, and only a success is a success.**

| Status | Meaning |
|---|---|
| 201 | This request made the publication, and the site serves the release. `Location` is the address of the publication |
| 200 | The publication of this key was there already, and the site serves its release |
| 422, 409 or 500 `publication-failed` | The publication ended as failed. The site serves what it served before |
| 503 `publication-not-finished` | The publication is on its way. Send the same request again; `Retry-After` says when |

A success carries the publication:

```json
{
  "id": "pub_…", "site": "sit_…",
  "kind": "publish", "state": "published", "finished": true,
  "idempotency_key": "second",
  "release": "rel_…",
  "manifest": { "sha256": "7089…de33", "bytes": 525 },
  "failure": null,
  "requested_by": "prn_…", "requested_at": "…", "updated_at": "…"
}
```

A publication that failed is a problem document with the same publication
in its member `publication`; `publication.failure` has the `code` and a
`detail`. The status says who can mend it:

| Status | `failure.code` | Who can mend it |
|---|---|---|
| 422 | `invalid-content`, `too-many-documents`, `release-too-large` | The tenant: change what is marked ready, and publish with a new key |
| 409 | `abandoned` | Nobody needs to: the publication was given up. Publish with a new key |
| 500 | `release-not-found`, `integrity-mismatch`, `not-deterministic` | The operator: what is stored is not what it should be. The failure is in the Worker's log |

**A failure never changes what is public.** A publication can fail only
before it starts to change what the site serves. Once that has started it
has one way left, forward, and the same request finishes it.

**The key makes the request safe to repeat.** The same key for the same
site always means the same publication: repeating a request never
publishes twice, and is told the same again. Use a new key for every new
request. A key that was used for another request is refused with 409
`idempotency-key-reused`.

A site has one publication at a time. While one is not finished, another
request is refused with 409 `publication-in-progress`, and the member
`publication` names the one that is open.

If the answer is 503 `unavailable`, a store did not answer and it is not
known how far the publication came. Send the same request again.

### `GET /v0/tenants/{tenant}/sites/{site}/publications` — `publication.read`

`{ "publications": [ … ], "publications_complete": true }`, newest first.

### `GET /v0/tenants/{tenant}/publications/{publication}` — `publication.read`

One publication. Reading is always 200, whatever the state: the
publication is what was asked for.

### `POST /v0/tenants/{tenant}/publications/{publication}/abandon` — `publication.request`

Gives up a publication that is not finished and has not begun to change
what the site serves. It takes no body. The publication ends as `failed`
with the code `abandoned`, the site serves what it served before, and the
answer is 200 with the publication.

- A publication that has failed already is answered as it is, with 200:
  giving up what has ended changes nothing.
- A publication that is `published` cannot be given up: 409
  `publication-published`. To serve an earlier release again, reactivate
  it.
- Once a publication is `activating`, it cannot be given up, because the
  change may already be made: 409 `activation-started`. Repeating the
  publication's own request finishes it.

### `GET /v0/tenants/{tenant}/sites/{site}/releases` — `publication.read`

The releases of the site, newest first.

```json
{
  "releases": [
    {
      "id": "rel_…", "site": "sit_…", "publication": "pub_…",
      "documents": 2,
      "manifest": { "sha256": "…", "bytes": 525 },
      "created_at": "…"
    }
  ],
  "releases_complete": true
}
```

## Problems

| Status | `urn:teigdeig:problem:` | Meaning |
|---|---|---|
| 400 | `invalid-request` | The request cannot be taken apart: its body is not one JSON object or has a member twice, or a query or a header is wrong |
| 401 | `not-signed-in` | The key is missing or wrong, or the principal is missing or unknown |
| 403 | `forbidden` | The caller's role does not include the permission; `permission` names it |
| 403 | `operator-required` | Only the operator can do this |
| 403 | `tenant-suspended` | The tenant is suspended and cannot be changed |
| 404 | `not-found` | The address names nothing that this request can see |
| 405 | `method-not-allowed` | The address does not answer to the method; `Allow` lists the ones it does |
| 409 | `tenant-slug-taken` | The slug belongs to another tenant; `tenant` names it |
| 409 | `entry-slug-taken`, `hostname-taken` | The name belongs to something else |
| 409 | `revision-moved` | The entry has a newer revision than `based_on`; `head_revision` says which |
| 409 | `publication-in-progress` | The site has an open publication; `publication` names it |
| 409 | `activation-started` | The publication can no longer be given up |
| 409 | `publication-published` | The publication is published and cannot be given up |
| 409 | `idempotency-key-reused` | The key was used for another request |
| 409 | `last-owner` | The tenant would be left without an owner |
| 411 | `length-required` | A body needs `Content-Length` |
| 413 | `body-too-large` | The body is larger than 1 MiB |
| 415 | `unsupported-media-type` | The body must be `application/json` |
| 422 | `invalid-input` | A member or a value is not acceptable; `problems` names each one |
| 422, 409, 500 | `publication-failed` | The publication ended as failed; `publication` has it, and the status says who can mend it |
| 500 | `internal` | Stored data is not what this software wrote; repeating will not help |
| 503 | `publication-not-finished` | The publication is on its way; repeat the request after `Retry-After` |
| 503 | `unavailable` | A store did not answer; whether the request took effect is not known. Repeat the request |
| 503 | `sign-in-not-available` | This environment is not a development environment. Repeating will not help |
| 503 | `misconfigured` | The studio's configuration cannot be used; it answers no request. Repeating will not help |

The answers 500 and 503 never describe what went wrong inside. The details
go to the log of the Worker.

## Limits of 0.1.0

| What | Limit |
|---|---|
| Body of a request | 1 MiB |
| Characters of the body of an article | 60,000 |
| Stored fields of one revision | 256 KiB; the schemas allow nothing larger |
| Documents of one release, the index included | 201 |
| Bytes of one release | 8 MiB |
| Items of a list | 200; the list says whether that is all |
| Sites of a tenant | 1 |
| Characters of a name | 100 |

The limits are small on purpose: a publication runs inside one request,
and what it reads and writes there is bounded before it starts. They rise
when the work that removes their reason is done; see [the
roadmap](../project/roadmap.md).
