# Validation: what was tried

A design that rests on a platform rests on facts about that platform. This
page keeps the facts apart by how they are known, with the day on which
they were checked:

1. **read** in the platform's documentation;
2. **observed** in the local runtime;
3. **measured** on the project's own code;
4. **not validated** — believed, and still to be confirmed.

The platform changes. Before a decision that rests on a number here is
relied on for real tenants, the number is checked again.

## Read in the documentation

Cloudflare's documentation, read on 2026-12-30 and 2026-12-31.

An earlier state of this page said that the studio needs the platform's
paid plan. That was a conclusion without evidence, and its first half was
wrong: the limit of 50 is for calls to addresses elsewhere, of which the
studio makes none. The rows about calls and about processor time below
say what the documentation says and what is not known. What each part of
the platform asks payment for is on a page of its own: [the platform's
plans](platform-plans.md).

| Fact | Where | Used by |
|---|---|---|
| A Worker has 128 MB of memory for each isolate, a bundle of at most 64 MiB, and one second to start | Workers: Limits | [0003](../adr/0003-rust-on-cloudflare-workers.md), streaming in [delivery](delivery.md) |
| The paid plan costs 5 USD a month and includes 10 million requests and 30 million CPU milliseconds; beyond that, 0.30 USD for a million requests and 0.02 USD for a million CPU milliseconds | Workers: Pricing | [0007](../adr/0007-delivery-through-a-worker.md), [what a request costs](delivery.md#what-a-request-costs) |
| The platform's cache in front of a Worker keys a response "by the request path, entrypoint, `ctx.props`, and (by default) the Worker version, not by hostname" | Workers: Caching | [0007](../adr/0007-delivery-through-a-worker.md) |
| A D1 database holds at most 10 GB on the paid plan (500 MB on the free one) and handles one query at a time | D1: Limits | [0008](../adr/0008-tenant-data-and-its-placement.md) |
| A D1 `batch()` is one transaction: all of its statements take effect or none | D1: Workers Binding API | Every change of more than one row |
| A statement for D1 has at most 100 bound values and 100,000 bytes of text; a text, and a row, has at most 2,000,000 bytes; a query, and a whole batch, may take 30 seconds | D1: Limits | The catalogue of statements is held to the first two by a native test; the largest stored fields are 256 KiB |
| For one request a Worker may make 50 subrequests on the free plan and 10,000 on the paid one, and separately 1,000 "subrequests to internal services" on the free plan (on the paid one, as many as the first limit). D1 allows 1,000 queries for an invocation on the free plan; a D1 `batch()` counts as one query. An operation on a key-value namespace or on a bucket counts among the 1,000 | Workers: Limits; D1: Limits; KV: Limits | [The bounds of a publication](publication.md): the largest release needs about 420 calls to the stores in one request, all of them to the platform's own stores. It fits both plans |
| A Worker has 10 ms of CPU time for a request on the free plan, and 30 seconds by default on the paid one. Waiting for a store does not count. "Each isolate has some built-in flexibility" for a Worker that "infrequently runs over" | Workers: Limits | A publication digests every document. What that costs in processor time has not been measured: see *Not validated* |
| A Worker can have about 5,000 bindings | Workers: Limits | [0008](../adr/0008-tenant-data-and-its-placement.md): a binding for each tenant's database does not scale |
| D1 can be restored to any minute of the last 30 days on a paid plan, and of the last 7 days without payment | D1: Time Travel | Backups, which do not exist yet |
| A Durable Object with SQLite storage holds at most 10 GB | Durable Objects: Limits | [0008](../adr/0008-tenant-data-and-its-placement.md) |
| R2 is strongly consistent: a read after a write sees the write | R2: Consistency model | [0006](../adr/0006-releases-and-activation.md) |
| R2 writes can be conditional on an ETag, and can carry a SHA-256 checksum that R2 verifies | R2: Workers API reference | [0006](../adr/0006-releases-and-activation.md) |
| R2 accepts one write a second for the same key | R2: Limits | One publication at a time for a site |
| R2 charges 4.50 USD for a million writes and 0.36 USD for a million reads; 10 million reads a month are free; data leaves without a charge | R2: Pricing | [What a request costs](delivery.md#what-a-request-costs) |
| Custom hostnames: 100 are included, each further one costs 0.10 USD a month; serving the apex of a customer's domain directly ("apex proxying") and metadata for each hostname need an Enterprise plan | Cloudflare for SaaS: Plans | [0012](../adr/0012-hostnames.md), [open decisions](../requirements/open-decisions.md) |

## Observed in the local runtime

The platform's own local runtime, in the pinned version
(`miniflare` 5.20261217.1), with the Workers of this repository compiled
to WebAssembly. Observed on 2026-12-30 and 2026-12-31.

All of these are checks of the end-to-end gate, so they are observed again
on every run. What is said of R2 and D1 is observed by the probe, which
asks the adapters of the Workers for everything that their ports promise
([testing](testing.md#the-contracts-of-the-ports)): 19 promises of the
bucket and 38 of SQL at the time of writing, each in the report by name.

### Requests

| Observation | Kept by |
|---|---|
| Two Workers can be routed by hostname on one address: the studio's hostnames to `studio`, everything else to `delivery` | The end-to-end gate |
| The hostname that a Worker sees in the URL of a request comes from the `Host` header, in lower case and without the port | The end-to-end gate |
| A `Host` with a port is answered like the hostname alone | `tools/e2e.py --observe` |
| `X-Forwarded-Host` does not change the URL that a Worker sees | The end-to-end gate |
| The `worker` crate's type for methods turns a method that it does not know into `GET`. Both Workers therefore read the method as text from the underlying request | The end-to-end gate (`PROPFIND` is refused) |
| A method in lower case (`get`) is refused by the runtime itself with 501, before a Worker runs | `tools/e2e.py --observe` |
| A streamed answer to `GET` carries the `Content-Length` that the Worker set | The end-to-end gate |
| An answer to `HEAD` carries it too | `tools/e2e.py --observe` |

### R2

| Observation | Kept by |
|---|---|
| A write with the condition "the ETag does not match `*`" stores the object only if none is there, and otherwise returns nothing and leaves the object as it is | The probe |
| A write with the condition "the ETag matches *e*" replaces only that version, and nothing where there is no object; the ETag is given without quotation marks | The probe |
| A replaced object has another ETag | The probe |
| A write with a SHA-256 checksum that does not match the bytes fails, as a first write and as a replacement, and changes nothing | The probe |
| `head()` returns the size and the SHA-256 checksum that was given at the write; an object that was written without one has none | The probe; the end-to-end gate, through delivery |
| The ETag follows the bytes: the same bytes under two keys have the same ETag. Nothing rests on it; the design must only not rest on the opposite | `tools/e2e.py --observe` |
| An object that loses its checksum, changes its bytes or disappears is not served: the public gets 503, and a publication that would contain it fails | The end-to-end gate, which damages the bucket |

### D1

| Observation | Kept by |
|---|---|
| A batch is atomic: when a statement is refused by a constraint, or cannot run at all, none took effect | The probe |
| Each statement reports the number of rows that it changed, alone and in a batch; a statement that changes nothing reports 0 also when it follows one that changed rows; an insert that becomes an update, and is held back by the condition of the update, reports 0; a statement that reads reports 0 | The probe |
| A number that is given is stored as an integer in a strict table, and a text of digits as text | The probe |
| An integer comes back exactly up to 53 bits. Beyond that it would come back rounded: the adapter refuses it, on its way in and on its way out | The probe |
| Foreign keys are enforced, and so is the kind of a column in a strict table | The probe |
| A violated constraint — a key, `NOT NULL`, `CHECK`, a foreign key, the kind of a column — is an error whose text ends with `SQLITE_CONSTRAINT` and the extended name of the constraint | The probe |
| A statement that cannot run — no such table, no such column, no SQL — is an error whose text ends with `SQLITE_ERROR`; one with too few or too many values says `Wrong number of parameter bindings for SQL query.` | The probe |
| The error that a Worker catches repeats its text in its `cause`; the adapter keeps one copy | The probe's report |
| A partial unique index is accepted | The end-to-end gate, which applies the migrations. That it is this index which refuses a second open publication is tested on the stand-in, not on D1 |

Two things were found by reading the source of the `worker` crate (0.10.0)
and not by observation, and they shape the adapter. Its wrapper around the
result of a statement reads the whole report of D1 into a fixed type, and
fails when a number of it does not fit: the size of a database of more
than 4 GiB does not fit into the 32 bits that such a number has in a
Worker, which would turn a statement that took effect into an error. And
several of its functions stop the Worker where the runtime throws. The
adapter therefore uses the bindings of the runtime themselves, reads only
the one number that the port promises, and has no path that stops the
Worker.

### The runtime

| Observation | Kept by |
|---|---|
| The clock tells a time of this age, and the random generator gives other numbers each time | The probe |
| The clock moved by some tens of milliseconds while the probe asked its stores about a hundred times | `tools/e2e.py --observe` |

### The build

| Observation | Consequence |
|---|---|
| The tool that packages a Worker, `worker-build` 0.10.0, downloads `wasm-bindgen` and the optimizer `wasm-opt` when it does not find them, and checks no digest of what it downloads | The build sets `WASM_BINDGEN_BIN` to a `wasm-bindgen` that was built from source, and passes `--no-opt` ([0015](../adr/0015-gates-and-tools.md)) |
| `worker-build` builds against a system-wide installation of a cryptographic library if it finds one, and that failed to link on the machine of the kickoff | The setup builds it with `AWS_LC_SYS_USE_SYSTEM=0` |
| A module that is built for release names folders of the machine that built it, in the places of its panics: the home directory of whoever built it, the folder of the toolchain. The first run of continuous integration showed it: the same commit gave modules of other sizes there than on the machine of the kickoff | The release profile trims those paths (`trim-paths`). The `wasm` gate fails for a module that names a folder of its builder, and prints the digest of each module, to be compared with another build of the same commit |

## Measured

The gate `wasm` prints the current sizes on every run and fails above its
budgets. At the time of writing, on 2026-12-31, without the optimizer:
`delivery` has 490,029 bytes, 158,145 compressed; `studio` has 881,964
bytes, 274,398 compressed.

**The same commit gives the same modules in two places.** The modules of
both Workers and of the probe had the same SHA-256 digest when they were
built on the machine of the kickoff and by continuous integration, on
another distribution of Linux. The gate prints the digests, so the
comparison can be repeated for any commit. It has been made for these two
places and for the modules only; the tools that are built from source
were not compared.

The *compressed* size is not such a number: it is what the compression
library of the measuring machine makes of the module, and the two places
differed by a few hundred bytes for identical modules. Both are far below
their budgets by either measure.

**The size of the modules, with and without the optimizer**, measured once
on an earlier state of the code of the same day:

| Module | With `wasm-opt` | Without | Difference |
|---|---|---|---|
| `delivery`, raw | 454,578 bytes | 509,023 bytes | + 12 % |
| `delivery`, compressed | 160,098 bytes | 162,272 bytes | + 1.4 % |
| `studio`, raw | 820,582 bytes | 915,697 bytes | + 12 % |
| `studio`, compressed | 281,111 bytes | 286,166 bytes | + 1.8 % |

Leaving the optimizer out costs under 2 % of the compressed size, which is
what the project's own budgets count: 256 KiB and 512 KiB. An earlier
form of this sentence said that the platform counts the compressed size.
Its documentation, read again on 2026-12-31, says the opposite: "There
is no compressed size limit. Only the uncompressed bundle size counts",
with one limit for both plans that is far above both modules.

**Not measured: processor time.** Nothing here says how much CPU a
request uses. The local runtime does not report it, and it is not the
platform.

**Measured once, as a bound and not as a result:** the time from sending
a request to having its answer in the local runtime, with its stores
included, on the machine of the kickoff. An ordinary request of either
Worker took under 2 ms; a publication took from 13 ms for one entry to
215 ms for 200 entries of 6.2 MB together. The table, and what may and
may not be concluded from it, is on [the page of
plans](platform-plans.md#processor-time-not-known).

## Not validated

Everything below is believed from documentation, and none of it has been
tried on a real account. It is the content of the milestone *evidence on
the real platform* in [the roadmap](../project/roadmap.md), which needs an
account that is not production — a [decision for the
owner](../requirements/open-decisions.md).

| Belief | Why it matters |
|---|---|
| The hostname that a Worker sees for a custom hostname is the customer's, and cannot be chosen by a header | The hostname decides the tenant |
| R2 and D1 keep on the platform every promise that the probe asks of them in the local runtime. The probe is made to be run there. **For R2 this cannot be tried on the baseline**, like the next two rows and the last: they stay here, by name, until the owner allows a trial on an account with the subscription ([0018](../adr/0018-the-baseline-needs-no-payment.md), rule 7) | The native tests stand for production |
| R2's conditional writes hold under real concurrency: of two writes that overlap, one is refused | The whole safety of activation. The local runtime and the tests show every order of two writes, not two at once |
| A read of R2 after a write sees it, from every location | A publication is visible to the next request |
| What D1 says when it cannot be reached. The adapter takes every error that it does not know for one that may be tried again, which is safe; the texts that it does know were seen in the local runtime only | Whether a failure is answered as 503 or as 500 |
| The limits of a statement and of a request as documented above: the local runtime enforces none of them | A statement or a publication that is too large would fail only on the platform |
| A request that the studio refuses without reading its body — too large, or not signed in — is answered, and whoever sent it reads the answer. In the local runtime the connection closes while the body is still being sent, and the answer was read in each of 1,600 tries; that an answer is never lost that way is not shown, there or on the platform | Whoever sends too much is told so, and does not just lose the connection |
| How a request body is delivered when its length is not what was announced | The studio reads at most 1 MiB, and checks the length that it was told and the length that it got |
| The time and the CPU time of a public request, with four reads and one hash | Cost and limits |
| The time and the CPU time of a publication, from the smallest to the largest allowed release, inside one request | The limit of 201 documents is a guess that errs on the small side. The free plan allows a request 10 ms of CPU time, and nothing says yet which publications stay within it |
| Custom hostnames: issuing a certificate, the states on the way, what a visitor sees meanwhile | The design of hostname onboarding |
| Prices as billed, compared with the list prices above | The cost model |

## Repeating it

```sh
python3 tools/gate.py e2e          # the checks
python3 tools/e2e.py --observe     # and what is observed without being required
python3 tools/gate.py wasm         # the sizes
```
