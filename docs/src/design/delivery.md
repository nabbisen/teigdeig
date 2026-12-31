# Delivery

Delivery answers the public. It is the simplest part of the system on
purpose: it reads four objects and decides nothing that a publication has
not already decided
([0005](../adr/0005-planes-and-workers.md),
[0007](../adr/0007-delivery-through-a-worker.md),
[0016](../adr/0016-provisional-public-contract.md)).

## What a request can influence

The public path looks at four things in a request, and at nothing else:

| Input | Used for |
|---|---|
| The method | `GET` and `HEAD` are answered; everything else is refused |
| The hostname | Chooses the site |
| The path | Chooses the document |
| `If-None-Match` | Decides between the document and "not modified" |

No cookie, no credential, no other header and no query string can change
the answer. The answer therefore never depends on who asks, which is what
makes it safe to let any origin read it.

The hostname is the one that the runtime reports for the request. Headers
that merely claim a hostname, such as `X-Forwarded-Host`, are never read.

## From a request to an answer

```text
hostname ──► canonical spelling          not a hostname ───────► 404
path ──────► a document path             not a path ───────────► 404

1. read  v1/hosts/{hostname}.json        none ─────────────────► 404
         its hostname is this hostname?  no ───────────────────► 503

2. read  …/sites/{site}/pointer.json     none ─────────────────► 503
         its tenant and site are the binding's?  no ───────────► 503
         it names a release?             no ───────────────────► 404

3. read  …/releases/{release}/manifest.json   none ────────────► 503
         size and SHA-256 are the pointer's?  no ──────────────► 503
         its tenant, site, release are the pointer's?  no ─────► 503

4. the manifest lists the path?          no ───────────────────► 404
   If-None-Match names the document?     yes ──────────────────► 304
   the object has the listed size and recorded SHA-256?  no ───► 503
   ──► 200, streamed
```

All of this is one pure function in `teigdeig-delivery`, from a request and
a reader of small objects to an answer. It is tested natively, with every
branch. The Worker around it is an adapter: it reads R2, checks the
document, and streams.

The Worker leaves no answer to the runtime. Whatever goes wrong in it — a
request that cannot be read, a store that throws — the public gets the
same 503 as for a release that could not be verified, and the reason goes
to the log. The runtime's own answer to an error would carry the text of
the error.

A client that already has the document is answered with 304 *before* the
object is looked at. Its copy is the bytes of the digest that it sent, so
the look would cost a read and protect nothing; and a client that holds a
document does not lose it because the store did.

### Not found is one answer

An unknown hostname, a site without a release and a path that the release
does not have give the same status, the same headers and the same body. A
stranger cannot use the public path to learn which hostnames are bound.

### Unavailable means "could not be verified"

Every object is checked against what named it: the binding against the
hostname, the pointer against the binding, the manifest against the
digest in the pointer, the document against the digest in the manifest.
If any link is missing where it must exist, or does not match, the answer
is 503. **Nothing is served that could not be verified.** A site that is
damaged goes dark; it does not show something else.

### How a document is checked

The manifest is small, so it is read whole and hashed on every request.

A document is not hashed again when it is served. It was written with its
SHA-256 checksum, which the store verified and recorded then. Before
serving, the Worker compares the recorded size and checksum with the
manifest, and then streams the object without holding it. An object
without a recorded checksum was not written by a publication, and is not
served.

This trusts the store to return the bytes that it checked when they were
written. Hashing every document again would mean holding it in memory, or
finding out that it is wrong only after it was sent.

## Headers

Every answer carries `X-Content-Type-Options: nosniff`, a
`Content-Security-Policy` that allows nothing and forbids framing,
`Referrer-Policy: no-referrer`, `Access-Control-Allow-Origin: *` and
`Access-Control-Expose-Headers: ETag, Retry-After`. A document also
carries its type from the manifest, its length, and an `ETag` that is its
digest. [The reference](../reference/public-contract.md) lists them.

### Pages of other origins

The site of a tenant is usually a page on another origin that reads this
interface from a browser. Three things follow.

- **Any origin may read every answer**, because no answer depends on who
  asks. No answer ever allows credentials.
- **A script can read the validator and the waiting time.** A browser shows
  a script of another origin only a short list of headers unless more are
  named; `ETag` and `Retry-After` are named.
- **A script does not send `If-None-Match` itself.** A browser asks first
  before it sends that header to another origin, with `OPTIONS`, and the
  public path answers no method but `GET` and `HEAD`. It does not need to:
  every document is sent with `Cache-Control: no-cache` and a validator, so
  the browser's own cache keeps the copy and checks it on every request,
  without a question and without the script doing anything. A program
  that is no browser sends the header as it likes.

The type of a document comes from a fixed list in the core, which has one
entry today. A manifest that names any other type cannot be read at all,
so a publication cannot make the public Worker serve, say, a script.

## Caching

0.1.0 caches nothing, and says so:

- Documents are answered with `Cache-Control: no-cache`: a copy may be
  kept and must be checked before it is used. The check is cheap for the
  reader — a 304 without a body — and it is exact, because the validator
  is the digest.
- Problems are answered with `Cache-Control: no-store`.
- **The platform's cache in front of the Worker is not enabled**, and the
  `policy` gate refuses a configuration that enables it. That cache is
  keyed by path and not by hostname, so it would answer one tenant's
  `/content/v0/index.json` with another's
  ([0007](../adr/0007-delivery-through-a-worker.md)).

So a publication is visible to the next request, everywhere, and the price
is that every request does the full work below.

## What a request costs

A request that is answered with a document makes **four reads** of the
object store: the binding, the pointer, the manifest and the document. A
304 makes three.

This section is the arithmetic of **paid operation**: what growing costs.
What the platform gives without payment, and where a release could be
kept on an account that cannot be billed, is on [the page of
plans](platform-plans.md).

With the platform's list prices, checked on 2026-12-31 — 0.30 USD for a
million requests to a Worker, 0.36 USD for a million reads of the store:

| For one million requests | USD |
|---|---|
| The Worker | 0.30 |
| Four reads each | 1.44 |

**The reads cost about five times as much as the Worker.** At the scale
that [the decision record](../adr/0007-delivery-through-a-worker.md) uses
for its arithmetic — 1,000 tenants with 100,000 requests each a month —
that is about 27 USD a month for the Worker and about 140 USD for the
reads, after what the plans include.

This is the first thing that a cache has to remove, and it can: the
binding, the pointer and the manifest are the same for every path of a
site, and a manifest never changes. What a cache must *not* do is serve one
tenant's object to another or hide a publication for an unstated time. Its
design — the keys, which contain the tenant and the site, and the stated
delay after which a publication is seen everywhere — is a later RFC, with
measurements on the real platform. The figures above are list prices and
arithmetic, not measurements.

## Limits and known gaps of 0.1.0

- **No cache**, as above.
- **Small objects are capped at 1 MiB.** A binding, a pointer or a manifest
  that is larger is treated as unreadable. A manifest of the largest
  release that 0.1.0 allows is far smaller.
- **No ranges, and no negotiation.** A document is answered whole, in one
  representation.
- **No preflight.** `OPTIONS` is refused like every other method that is
  not `GET` or `HEAD`, so a browser sends another origin's script no
  request that it would first have to ask about. Reading needs none; see
  [pages of other origins](#pages-of-other-origins).
- **A suspended tenant's site stays up.** The public Worker has no
  database and does not know the state of a tenant. See
  [tenancy](tenancy.md) and [the open
  decisions](../requirements/open-decisions.md).
- **Nothing has been measured on the real platform**: not the time of a
  request, not the CPU time of hashing a manifest, not the behaviour of
  custom hostnames. [Validation](validation.md) lists what was observed in
  the local runtime and what still has to be confirmed.
