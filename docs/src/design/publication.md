# Publication

A publication is the only way from private to public. This page gives its
steps, the reason for their order, and the argument that the public never
sees anything but a complete release
([0006](../adr/0006-releases-and-activation.md)).

## What must hold

Whatever fails, and whenever:

1. **All or nothing.** The public sees the release that was served before,
   or the new one, complete. Never a mixture.
2. **A failure changes nothing.** A publication that fails leaves the site
   exactly as it was — and a publication that has begun to change what the
   site serves can no longer fail.
3. **Nothing is published by accident.** Only revisions that were marked
   ready when the publication was requested go out.
4. **Exactly once.** Repeating a request never publishes twice.
5. **Going back is certain.** An earlier release can be served again
   without rebuilding anything.
6. **The work is bounded.** What one request reads and writes is limited
   before it starts, whatever a tenant has stored.

## Two kinds, one history

| Kind | Does |
|---|---|
| `publish` | Builds a new release from the ready revisions, and serves it |
| `reactivate` | Serves an earlier release of the same site again |

Both are publications, with one history and one rule: **the pointer of a
site changes through a publication and through nothing else**.

## The states

```text
publish:     requested → validating → building → uploading → verifying → activating → published
reactivate:  requested ─────────────────────────────────────→ verifying → activating → published

from any state before activating → failed
```

A state is stored before its work is done, and the next state is stored
only when the work succeeded. Every step can be repeated without harm, so
an interrupted publication is continued, never restarted.

| State | What the step does | Why repeating it is harmless |
|---|---|---|
| `requested` | Nothing. The inputs were frozen with the request. | — |
| `validating` | Measures the frozen inputs — how many, and how many bytes together — before it reads any of them. Then checks every frozen revision against the version of the schema that it names. | It only reads. |
| `building` | Makes the documents and the manifest, and stores the manifest's digest and size. | Building is deterministic. |
| `uploading` | Compares the manifest with the stored digest, then writes every document and the manifest, each *only if absent*. | The keys are digests and a new identifier; an object that is present is not overwritten. |
| `verifying` | Reads the manifest back and checks it by size and digest; confirms every document that it names by size and recorded digest. | It only reads. |
| `activating` | Replaces the site's pointer, on the condition that it is still the version that was read. Then records the release and ends the publication as published. | The condition fails for a writer that is late. |

A step moves a publication on with a statement that names the state that
it read. When another request moved the publication in the meantime, the
statement changes nothing, and the step reads the publication again and
goes on from where it is. Nothing is ever written into a state that was
not read.

### A publication fails before activation only

`failed` says: *the site serves what it served before*. That is true only
as long as the pointer has not been touched. So a publication can end as
failed from the five states before `activating`, and from no other.

- The statement that records a failure names the state in which the
  failure was found, and only the five states. A failure that was found in
  a state which the publication has left is not recorded.
- From `activating` on there is one way, forward. Everything that could be
  wrong with the release was found before; what can still go wrong is a
  store that does not answer, and then the same request is repeated.
- In the code, the step of activation has no way to answer with a failure:
  the steps before it return *"it failed"* as a value, and this one
  cannot.

A publication whose pointer is written therefore never ends as failed,
whatever happens around it, and a test holds it to that.

## The request

```text
POST …/sites/{site}/publications      Idempotency-Key: K
```

1. The session must have `publication.request`.
2. If the site has a publication with the key K: it must be the same
   request, and it is *continued* from wherever it is. A finished one is
   returned as it is.
3. Otherwise a publication is inserted **and its inputs are frozen, in one
   transaction**: the ready revision of every entry, at this moment.
   The insert carries its own condition — *no publication of this site is
   open, and none has this key* — so two requests at once cannot both be
   accepted.
4. The publication is driven as far as it goes inside this request.

Freezing in the accepting transaction is what makes property 3 hold. A
revision that is saved or marked a moment later belongs to the next
publication, whatever the timing.

A site has **one publication at a time**. A second request is refused, and
the refusal names the publication that is open. The schema holds the same
rule as a unique index, as a second line.

Two requests that arrive together are told apart by what the insert did
and by what is found afterwards:

| What the request finds | Answer |
|---|---|
| Its own key, with the same request | It continues that publication: two requests with one key are one publication |
| Its own key, with another request | 409 `idempotency-key-reused` |
| Another publication that is open | 409 `publication-in-progress`, naming it |
| Nothing, although the insert was refused: the other publication ended in between | 503 `unavailable`: the same request, sent again, is accepted |

### What the answer says

The status of the answer says how the publication ended, and only a
success is a success
([the interface](../reference/development-api.md)):

| The publication | Answer |
|---|---|
| `published`, made by this request | 201, with its address |
| `published`, found | 200 |
| `failed` | A problem `publication-failed`, whose status says who can mend it: 422 the tenant, 409 nobody needs to, 500 the operator |
| Not finished, because other requests moved it while this one worked | 503 `publication-not-finished`, with `Retry-After` |

A program that only looks at whether the status is a success can therefore
not take a failure for a publication.

## Building is a function

A release is built from the frozen inputs and from nothing else: no clock,
no new identifier and no order of arrival enters a document.

- A document is JSON with a fixed order of members and no spaces.
- The time in the manifest is the time at which the publication was
  *requested*, which is stored, not the time at which it is built.
- The identifier of the release is made when the publication is requested,
  and is stored with it.

So building twice gives the same bytes. The step `uploading` relies on it:
it compares the release that was built — in this request or, when the
request is a repetition, anew — with the digest that `building` stored. A
difference ends the publication as failed with `not-deterministic`, before
anything is written.

The same property gives content addressing its use: an entry that did not
change between two releases is the same document, stored once.

## Writing without overwriting

Documents and manifests are written *only if absent*, each with its SHA-256
checksum, which the store verifies and records.

- **Stored:** done.
- **Already there:** nothing is written, and nothing is asked. This is a
  repeated step, or a document that an earlier release already had — or an
  object that is not what it should be. Which of them it is, the next step
  finds out.

`verifying` then confirms every object that the manifest names, by its size
and by the digest that the store recorded when the object was written. An
object that is missing, has another size, another digest or no recorded
digest ends the publication as failed with `integrity-mismatch`. Nothing
is activated before every object was confirmed, and nothing is overwritten
at any point.

Nothing that a release names is ever changed after it was written.

## The work is bounded

A publication runs inside one request, and a request must not be able to
grow with what a tenant has stored. Every amount is limited before the
work that depends on it begins.

| Bound | Where it is kept |
|---|---|
| A release has at most 201 documents: 200 entries and the index | The request freezes at most 201 entries, one more than fit, so that too many are known to be too many. `validating` counts them before it reads one, and fails with `too-many-documents` |
| The entries of a release have at most 8 MiB together | `validating` adds up their stored sizes in the same count, and fails with `release-too-large` |
| The fields of one revision have at most 256 KiB | Checked when a revision is saved; the schemas allow nothing larger |
| A release is built once in a request | The steps of one request share what was built |
| The bucket is asked twice for each document: one write, one confirmation | `uploading` only writes, `verifying` only confirms |

For the largest release that is about 420 calls to the stores in one
request; a test holds a publication to one reading of its inputs and two
calls to the bucket for each document. The platform counts calls to its
own stores apart from calls to addresses elsewhere, and allows 1,000 of
them for a request on its free plan and 10,000 on its paid one
([validation](validation.md)): the calls of the largest release fit
either.

**The processor time of a publication is not known.** A publication
digests every document, and the platform's free plan allows a request 10
milliseconds of processor time. Nothing has measured a publication against
that: the local runtime does not enforce the limit and does not report the
time. Whether the largest release fits, and where the boundary lies, is
for the first runs on the platform to show
([validation](validation.md#not-validated)). Larger sites need publication
to continue across requests in any case; see the limits below.

## Activation

Everything before this step is invisible to the public. Activation is one
conditional write, and it is where a writer that was delayed must be
stopped.

```text
up to three times:
    1. read the pointer, with its version
    2. it already names this release?        → done
    3. the publication is still `activating`? no → stop: somebody else finished it
    4. replace the pointer with generation + 1,
       only if it is still the version that was read
                                              stored → done
                                              not stored → again from 1
```

The order of 1, 3 and 4 is the argument. Take a writer that reads the
pointer, sleeps, and wakes up after its publication was finished by another
request and a later publication has been activated:

- If it had already read the pointer, its replacement fails: the pointer is
  no longer the version that it read.
- If it reads the pointer after waking, it sees a pointer that does not
  name its release, asks for the state of its publication, finds it
  finished, and stops.

The version of a pointer never repeats, because the pointer contains a
generation that only grows.

After the pointer is replaced, one batch records the release and sets the
publication to `published`. If the request stops between the two, the
publication is still `activating` while the site already serves the new
release. The next request with the same key reads the pointer, finds that
it names the release, and completes the record. **The database says what
was intended; the pointer says what is served.**

## Failed, or interrupted?

Two kinds of problem are kept strictly apart.

| | A fact | A store that does not answer |
|---|---|---|
| Example | A frozen revision is invalid; an object is not what the release says | D1 or R2 returns an error or times out |
| The publication | Ends as `failed`, with a code | Stays in its state |
| The request | A problem `publication-failed` | 503 `unavailable` |
| Repeating it | Is told the same: start a new one after the cause is mended | Continues: use the same key |
| The site | Serves what it served before | Serves the old release or the new one, complete |

The failure codes, by who can mend the cause:

| Cause | Codes | Status |
|---|---|---|
| The content that is marked ready | `invalid-content`, `too-many-documents`, `release-too-large` | 422 |
| The publication was given up | `abandoned` | 409 |
| What is stored is not what it should be | `release-not-found`, `integrity-mismatch`, `not-deterministic` | 500, and a line in the Worker's log |

## Giving up

A member with `publication.request` can *abandon* a publication that is not
finished and has not reached `activating`. It ends as failed with the code
`abandoned`, and the site is free for a new publication.

- From `activating` on, a publication cannot be given up: its pointer may
  already be written. Its request is repeated instead, and finishes it.
- A publication that is published cannot be given up either. What it did
  is undone by a reactivation, which is a publication of its own.
- A publication that has failed already is returned as it is.

Giving up is one statement that names the states in which it is allowed.
A request that is working on the same publication at that moment finds
that its own next statement changes nothing, reads the publication again,
and stops: what was given up stays given up.

## Going back

A reactivation names a release of the same site. It skips the building
steps, **verifies the release again** — the manifest and every document —
and activates it. Going back therefore cannot activate a release that has
been damaged since it was published.

It makes no new release, and it does not change which revisions are marked
ready: what the tenant is working on stays as it is.

Reactivating the release that is already served succeeds and changes
nothing.

## What tests prove it

The use cases run against the real SQL engine and a bucket in memory, with
a switch that makes any single call fail.

- **Stopping anywhere.** For a first publication, a later one and a
  reactivation, the test first records every call that the request makes
  to a store. Then, for *each* call and in *both* ways — the call fails
  before it takes effect, and the call takes effect and its answer is
  lost — it runs the request in a new, identical world and checks that the
  public sees exactly the old state or exactly the new one; that the same
  request, made again, ends as published; that the pointer moved exactly
  once; that exactly one release was recorded; and that a third request
  changes nothing at all.
- **Never failed once public.** A publication whose pointer is written
  never ends as failed, whatever is done to it afterwards; and through the
  interface a publication that is public is never answered as failed.
- **A delayed writer** is held at the read of the pointer, and at its
  replacement, while another request finishes the publication and a later
  one is activated. When it goes on, it writes nothing. The same holds for
  a reactivation that was delayed, which cannot move a site back.
- **What was found in a state that the publication has left** is not
  recorded; a publication that is given up under a writer stays given up.
- **Two writers of one publication** activate it once: one generation, one
  release. The same request twice at once is one publication.
- **One at a time:** while a publication is open, another request for the
  site is refused and names it; a key that another request took in the
  same moment is refused; a request that just missed another publication
  is asked to come again.
- **Frozen inputs:** what is saved or marked after the request is not in
  the release.
- **Bounds:** a publication with too many entries, or with too many bytes,
  fails without reading any of them; a publication reads its inputs once
  and asks the bucket twice for each document.
- **Determinism:** building is repeated and compared, and a planted
  difference fails the publication.
- **Damage:** a missing or altered object, and an object without a recorded
  digest, fail verification; a damaged release cannot be reactivated; the
  site keeps serving what it served. The end-to-end gate does the same to
  the real bucket of the local runtime.
- **Planted defects** in this code were each found by a test.
  [Testing](testing.md#checking-the-tests) lists them.

## Limits and known gaps of 0.1.0

- **A publication runs inside one request.** A release therefore has at
  most 201 documents and 8 MiB. Larger sites need publication to continue
  across requests, by a queue or a workflow; the state machine is built
  for that, and the driver is scheduled work.
- **An interrupted publication waits for its request to be repeated.**
  Nothing finishes it in the background yet. Until it is finished or
  abandoned, the site accepts no other publication.
- **A suspended tenant cannot finish a publication that is being
  activated.** Finishing needs the permission to publish, which a suspended
  tenant does not have; the site may already serve the new release while
  the record still says `activating`. Nothing is wrong with what is public,
  and the record is completed when the tenant is active again. Who may
  finish it otherwise belongs to the work on operations.
- **Publishing with nothing marked ready is allowed**, and makes a release
  whose index is empty: that is how a site is emptied. Nothing asks
  whether it was meant. The pages of the studio will show what a
  publication contains before it is requested.
- **A reactivation is undone by the next publish.** Going back changes what
  is served, not what is marked ready; the next publish builds from the
  marks again. The pages of the studio have to say so where somebody goes
  back.
- **What was published once stays in its release.** Marking an entry as
  not ready keeps it out of the next release; the earlier releases still
  hold it, and can be reactivated. Removing something for good — an error,
  a request for erasure — needs releases to be withdrawn, which is not
  built ([open decisions](../requirements/open-decisions.md)).
- **A damaged object blocks the publications that need it.** Objects are
  never overwritten, so a document that was damaged in the store cannot be
  rewritten by publishing again. There is no tool to repair one yet.
- **A damaged or lost pointer stops its site, and nothing repairs it.**
  No request of the product damages a pointer. If the store does, the
  site serves nothing, the next publication stays in activation and
  cannot be given up — the pointer may already have named its release —
  and no operation writes a pointer anew. The refusal to give it up says
  "repeat its request to finish it", which is not true then. The
  overview of the whole tenant fails as well, because it reads the
  pointer of each site. [RFC 003](https://github.com/nabbisen/teigdeig/blob/main/rfcs/accepted/003-the-foundation-corrected.md), accepted and not built yet, will end a
  publication as failed when its verification finds the pointer
  unusable — one that is already in activation stays — and will make
  the overview answer. It does not repair. Repairing it is a tool of the
  operator, like repairing a damaged object, and is planned with
  *Operations*.
- **Two statements of a publication read more as more is stored**: one
  looks through the publications of the site, one through the entries
  of the tenant. That is against rule 6 at the head of this page, and
  [RFC 003](https://github.com/nabbisen/teigdeig/blob/main/rfcs/accepted/003-the-foundation-corrected.md), which is accepted and not built yet, corrects it.
- **Nothing is collected.** Objects of failed publications and of old
  releases stay. Collection will follow the manifests that are retained.
- **No preview.** Looking at a release before it is activated needs an
  authenticated path to it, which comes with the studio's pages.
