# Unit 001-01 — Reading the foundation

**RFC.** [RFC 001](../../done/001-foundation-and-walking-skeleton.md),
all of it; in particular its acceptance criteria and its risks.
**Depends on.** Nothing.

## Purpose

Somebody who did not build the foundation reads it as the one who has to
build on it, runs it, tries to make it break its own claims, and writes
down what does not hold. The result is a list of findings and questions.
Nothing in the repository changes.

This is the second pair of eyes that decision record 0002 asks for.

## Read first

In this order:

1. `README.md`, `ROADMAP.md`, `CHANGELOG.md`.
2. In the book (`docs/src/`): the introduction; *The idea*; *Goals and
   non-goals*; *The people*; the glossary.
3. *Development* — all of it, before running anything.
4. *How the project works*, and *Versions and releases*.
5. The design pages, each whole: architecture, tenancy, content,
   publication, delivery, security, testing, validation, the platform's
   plans.
6. The decision records, 0001 to 0018. They are short. The last two are
   proposals.
7. *Open decisions*, and *Departures from the starting documents*.
8. The two reference pages of the interfaces, and the layout of the
   bucket.
9. The code, in the direction of its dependencies: `crates/core`,
   `crates/delivery`, `crates/app`, `crates/api`, `workers/adapters`, the
   two Workers. Then what exists for tests: `crates/port-contracts`,
   `crates/testkit`, `workers/probe`. Read the tests as closely as the
   code.
10. `migrations/`, and `tools/`, the checks of the `policy` gate and their
    planted defects included.

## What changes

Nothing in the repository. Scratch work stays outside it.

## What does not change

Everything.

## Steps

### 1. Run it

1. `python3 tools/dev.py setup`, from a clean copy. Note how long it
   takes and anything that it needed and did not say.
2. `python3 tools/gate.py`. Every gate must pass on a clean copy of
   `main`. If one does not, stop and report: nothing else matters until it
   does.
3. Walk through the quick start by hand, exactly as written. Every command
   on that page must do what the page says.

### 2. Compare the documents with the code

For each design page, take every sentence that claims something about
behaviour — "is refused", "cannot", "never", "always", "only" — and find
the code that makes it true and the test that would fail without it.

A finding is:

- a sentence that says more than the code does;
- a sentence that has code and no test;
- a test that could pass for the wrong reason;
- two documents that disagree;
- a requirement marked *Built* that is not, or not wholly.

### 3. Try to break it

Use the local runtime and the tests. Write new tests in a scratch copy if
that helps. The foundation claims that none of the following is possible;
try each:

**Between tenants**

- As a member of one tenant, read or change an entry, a revision, a
  publication or a release of another: with the other tenant's identifier
  in the address, and with your own tenant in the address and the other's
  identifiers behind it.
- Tell an existing tenant from a missing one, as a stranger, by any
  difference in an answer: status, headers, body, or which check answers.
- Bind a hostname to a site of a tenant that the site does not belong to.
- Find a statement in the catalogue that reads or writes a row of tenant
  data without the tenant of the session.
- Make a value of `TenantAccess`, `TenantSession` or `OperatorAccess`
  without the check that is supposed to make it.
- From code that is not a use case, take a store out of the ports, or hand
  SQL to a database as text.

**Between private and public**

- Make the public Worker answer with anything that was not published: a
  draft, a revision that is not ready, an author, a member.
- Make it answer for a hostname that is not bound, or with another site's
  content: with headers, with odd spellings of the hostname, with odd
  paths.
- Find a way for the public Worker to reach a database.

**Publication**

- Make a site serve a mixture of two releases, or part of one.
- Publish twice with one key, or make two publications of one site run at
  once.
- Move a site back to an older release with a writer that was delayed.
- Make a publication end as *published* although an object of its release
  is missing or different.
- Get into a state from which the site can neither be published nor
  repaired by repeating a request or giving a publication up.
- Make a publication end as *failed* although the site serves its release.
- Make one request read or write an amount that grows with what a tenant
  has stored.

**The interface**

- Learn anything without the development key.
- Reach the studio on a public hostname, or public content on the
  studio's.
- Send something that makes a Worker fail without a problem document: an
  odd method, a huge or broken body, an odd header.

**The stand-ins and the adapters**

The native tests prove their claims on stand-ins for the stores. The
contracts of the ports are what ties those to the adapters of the Workers.

- Find something that a use case relies on from a store and that no check
  of `crates/port-contracts` asks for.
- Find a difference between a stand-in and its adapter that the contracts
  would not notice. Read `workers/adapters` beside
  `crates/testkit/src/sqlite.rs` and `crates/testkit/src/bucket.rs`.
- Make the probe answer anywhere but in the local runtime of the tests,
  or reach the door that damages the bucket from anything that could be
  deployed.

**The tools**

- Make a gate pass although what it guards against is present: plant the
  violation, run the gate, restore the file.
- Find a part of a rule of the `policy` gate that none of its planted
  defects covers (`tools/checks/selftest.py`).

### 4. Look ahead

Read RFC 002 (`rfcs/proposed/`), which you will build if it is accepted,
together with the page *The interface for people* of the book, which it
is built to. Say what in the foundation will be in its way, and what you
would need that is not there. Say also which of its acceptance criteria
you could not show to hold with the tools that you have, and where one of
its sentences can be read in two ways.

## Acceptance checks

1. The report says for each of the three parts of step 1 what happened.
2. The report has a section for each design page, with its findings or
   with the sentence "no findings".
3. The report says for each attempt of step 3 what was tried and what
   happened. An attempt that was not made is named as such.
4. Each finding says where, what was expected, what was found, and how to
   see it again.
5. Nothing in the repository was changed.

## Evidence to hand in

The report itself, as a review request in the form of
`rfcs/templates/review-request.md`: its section "Noticed, and not decided"
carries the findings, most serious first. For each finding that can be
shown by running something, the command or the test.

## When to stop and ask

- A gate fails on a clean copy of `main`.
- An attempt of step 3 succeeds. That is a problem of security: describe
  it to the architect and nowhere else, and go on with the other attempts.

"No findings" is a statement, and it is relied on. Do not answer your own
questions by deciding: the architect answers them.
