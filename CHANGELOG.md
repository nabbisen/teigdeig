# Changelog

Everything that somebody who uses or runs teigdeig can notice, under the
version that brings it. The versions follow [Semantic
Versioning](https://semver.org/spec/v2.0.0.html). While the first number
is 0, the number promises nothing about compatibility; a change that
breaks is named as one. A tag is the version without a letter in front.

## Unreleased

Nothing that changes what teigdeig does. The work since 0.1.0 is design
and rules. The version of the trunk is `0.2.0-dev`: not a release.

**For developers**

- The `policy` gate has a tenth check, `release`. It holds: the version
  of the workspace, which is three numbers of the major version that the
  owner decided, with `-dev` between releases; the changelog; the
  migrations that 0.1.0 released, which are as they were released — a
  schema changes by a new file; the versions of the schemas of content
  that 0.1.0 released, each kept in a file of `schemas/`, which do not
  change either; and the version in which the code names each interface
  that others build on.

- The `policy` gate refuses more, and reads Rust as the compiler does:
  as words, without comments and without what a string holds. It
  refuses every way of bringing code into a build that a search for
  `.rs` files does not see — an attribute that sets a `path`, a `path`
  of a target in a manifest, `include!`, a build script, a folder that
  is a link; a `mod tests` that is not under `#[cfg(test)]`; a second
  configuration file of a Worker under any name that begins with
  `wrangler.`; the implementation of a port outside the files that are
  listed; and a crate that does not take the lints of the workspace. It
  counts where a Worker names a binding. Its self-test fails when an
  alternative of a rule, or the case of a reporting line, is left out.
- The `policy` gate also refuses a macro that is defined outside the
  three files that have one; `batch` and `dump` of a database in a
  Worker; and a build with a version of the runtime whose method names
  were not read again.
- The `test` gate has a second step. An example that must not compile
  is a file of the test kit that names its error; the gate fails when
  the compiler takes it, or refuses it for another reason or on another
  line.
- The stores come out of the ports sealed: only the use cases open one,
  and ports cannot hand out the seal of others. The key that the ports
  were handed with every call is gone. The `policy` gate also refuses
  `test` or `cfg` imported under another name, and `cfg!(test)`, in
  product code.
- The tool of the `e2e` gate reads an answer that comes before it has
  sent the whole body. The gate had failed once for that reason.
- A session, of a tenant or of the operator, carries the ports that it
  was opened on, and no use case takes ports beside it. The `policy`
  gate holds the module that makes sessions and the places that say
  whom a request acts for. In product code the word `test` stands in
  one place: where a file declares its tests.

**In the documentation**

- The rules of the schedule and of versions are accepted (decision
  record 0017). A milestone is known by its name and is authorized by
  itself; series 0 does not end at 0.9.0; a first major version is made
  by the owner's explicit decision, in words that contain `1.0.0`, and
  is not on the schedule. A page says what every number of the project
  means, how a release is made, and what is done when one was wrong.
- The roadmap is authorized, with its first two milestones: *The
  studio's first pages* and *Evidence on the real platform*.
- The languages of the studio (English and Japanese) and the level of
  accessibility (WCAG 2.2, level AA) are decided. Two pages say who
  teigdeig is for, and what an interface owes them.
- The baseline of teigdeig needs no payment at the provider (decision
  record 0018). A page says part by part what the platform gives without
  payment and what it does not, and what the baseline does not promise:
  above all, to stay up against somebody who means to stop it. An
  earlier statement, that the studio needs a paid plan, was corrected
  before the release.
- RFC 002, *The studio's first pages*, is accepted, after two independent
  readings corrected it: in seventeen places, and then in thirteen.
- How HTML is made is decided (decision record 0019): by a small builder
  of our own, after a trial of four ways.
- Three open decisions are decided, each for exactly what it decides:
  what the public gets, as a direction (D-01); how trials reach the real
  platform (D-06); that real tenants may come before a first major
  version, as a pilot (D-17). What each left open has a number of its
  own (D-19 to D-21), and D-22 asks who reviews independently.
- The development team read the foundation, ran it and tried to break
  it. No request reached another tenant's data or anything unpublished.
  Claims that are held by less than the documents said are listed in
  RFC 003, *The foundation, corrected*. The owner accepted it and
  authorized its milestone to come first; it is built in part.
  How a proof of access is kept shut is decision record 0020, which
  is built: the sealed stores, and the sessions that carry their
  ports.
  Until all of it is built, the design pages say where they still
  say too much: about what the bucket's keys contain, and about a
  damaged or lost pointer, which nothing repairs yet.
- The rule about typed text (Q-UND-6) says what RFC 002 says: text is
  kept wherever it can be, and where it cannot be, the person is told.
  It had still named one case where the RFC lists several.

## 0.1.0 — 2026-12-31

*The foundation.* The first release: one thin path through the whole
architecture, and everything that later work stands on. It is a record of
a state, not something to use.

It runs on a developer's machine only. **It must not be deployed**: its
only sign-in is one for development, which proves nothing about who is
calling.

### What it contains

**For the public**

- A tenant's published content, read at the tenant's hostname: an index
  and one document for each entry, as JSON, under `/content/v0/`. The
  contract is provisional.
- Answers that can be verified and cached correctly: a validator that is
  the digest of the document, `304 Not Modified`, `HEAD`.
- Readable from a page of any origin, with the validator and the waiting
  time visible to its script.
- One answer for everything that is not found, which says nothing about
  which hostnames exist.
- Nothing is served that could not be verified: a site whose stored
  release is damaged answers `503` and shows nothing else.

**For members of a tenant**, through an interface for programs, for
development:

- Entries of two starter kinds, `article` and `event`, validated strictly.
  Text is stored exactly as it was sent, or refused with the character
  that it may not have.
- Revisions that never change, with their author and time. A save that is
  based on an old state is refused, and a save answers with the revision
  that it wrote.
- Three separate acts — save, mark ready, publish — each with its own
  permission.
- Publication as one step for the public: an immutable release is built,
  verified, and then activated. A failed publication changes nothing, and
  a publication that has begun to change the site can no longer fail. A
  repeated request publishes once.
- An answer to a request to publish whose status says how the publication
  ended: only a publication that is public is answered as a success.
- Serving an earlier release again.
- Four provisional roles: owner, editor, publisher, viewer. A member is
  shown the permissions that work at this moment.
- Lists that say whether they are complete.
- Refusals with stable names, in an order that tells nobody about a
  request that they may not make.

**For an operator**

- Creating principals and tenants, and binding hostnames to sites.
- No access to a tenant's content.

**For developers**

- Two Workers in Rust for Cloudflare's platform, and a local runtime for
  both: `python3 tools/dev.py demo`.
- Eight gates in one command: `python3 tools/gate.py`. The project's own
  checks are tested on planted defects each time they run.
- What the stores must do for the design to hold, written once and asked
  of both: of the stand-ins that the tests use, and of the adapters of the
  Workers in the local runtime.
- Built modules that name nothing of the machine that built them.
- The documentation as a book in `docs/`.

### Known limits

- No real sign-in, no sessions, no pages for people.
- No media, no kinds of content of a tenant's own, no rendering of pages.
- No cache: every public request reads the object store four times.
- A release holds at most 200 entries and 8 MiB, because a publication
  runs inside one request.
- An interrupted publication is finished when its request is repeated;
  nothing finishes it in the background.
- A list holds at most 200 items, and there is no way to ask for more.
- Publishing with nothing marked ready empties a site, and nothing asks
  whether that was meant.
- Serving an earlier release again lasts until the next publish, which
  builds from what is marked ready.
- Nothing can be removed: no member, no hostname, no entry, no tenant.
  What was published once stays in its release.
- A request to create a principal that is repeated makes a second
  principal.
- A suspended tenant's site stays public, and no operation suspends a
  tenant.
- No limits on the rate of requests, no quotas, no audit log, no backup,
  no export.
- Nothing was tried on the real platform. What was observed in the local
  runtime, and what still has to be confirmed, is in the book, in the
  chapter *Validation*.
