# RFC 003 — The foundation, corrected

**Status.** Accepted
**Tracks.** The milestone *The foundation, corrected*. Requirements
F-TEN-4, F-CNT-2, Q-SEC-1, Q-SEC-2, Q-ENG-3, Q-ENG-8 and Q-ENG-9;
decision records 0010, 0013, 0015 and 0020; the claims of the design
pages that are named below.
**Touches.** `teigdeig-app` (the ports, the sessions, the catalogue of
statements), `teigdeig-api`, `teigdeig-port-contracts`, `teigdeig-testkit`,
the adapters, both Workers; one new migration for each database; the
checks of the `policy` gate and their self-test; a new step of the `test`
gate; the tools that start the local runtime; the design pages, the
reference of the interface and the quick start.

## Summary

The development team read the foundation as the people who have to build
on it, ran it, and tried to make it break its own claims (unit 001-01).
No request to the running product reached another tenant's data or
anything unpublished. But some claims of the design are held by less
than the documents say: two of the three things that "the compiler keeps
shut" can be opened by a crate that implements the ports; the `policy`
gate passes with six kinds of the violation that it guards against in
place; seven tests or checks, and one promise of a port, cannot fail for
the reason that they name or do not exist; and statements of a
publication read more as a tenant stores more. This RFC corrects each,
and adds for each the check that would have found it.

**Accepted by the owner on 2026-12-31**, who asked that it be verified
before the acceptance was recorded. It was read against the code twice
by reviewers who did not write it: once before it was proposed, and
once after the owner's word. Both readings found the idea of each part
sound and its sentences in need of correction — thirteen findings, then
ten — and the text below is the corrected one. What stays a limit after
this RFC is listed in one place, under *Limits that remain*.

## Why

The foundation is what every later milestone stands on, and its value is
that its claims are checked, not that they are written. Each finding
below is a claim that holds today — by the care of whoever wrote the
code — and would not be noticed if it stopped holding. Building the
studio's pages on that would mean adding a second interface, with
sessions and forms, on top of boundaries that a mistake could open
without a gate turning red.

Nothing here was found by a user, and nothing is deployed. That is the
cheapest moment at which these can be found.

**What was found**, in the words of the review of unit 001-01. "Shown"
means that the development team planted the defect in a scratch copy and
ran the gates named:

| # | Found | Shown by |
|---|---|---|
| 1 | A crate that implements `Ports` is handed the key of the use cases with every call, and can use it on the ports that it wraps: it took the bucket out, and replaced another tenant's pointer | A module in `teigdeig-api`; `policy`, `fmt`, `lint`, `test` held |
| 2 | `open_session` asks whatever ports its caller brings. With ports that answer "owner", the owner of one tenant got a session of another, saved a revision there and published it | The same module |
| 3 | The `policy` gate held with each of these in place: a second function that makes a proof, in the file where one is allowed; SQL as text in the studio Worker; product code in a file named `tests.rs`; a source file outside `src/`, brought in by `#[path]`; the public Worker asking for a database by `Env::d1(env, …)`; a second configuration file beside the one that is checked | One patch each |
| 4 | Of the 34 alternatives in the two patterns that forbid — private content, bindings — the removal of 28 is noticed by no case of the self-test. One line that reports a problem is reached by no case | A script that removes one at a time |
| 5 | The three examples that must not compile pass when they fail for another reason, and when a wrong error code is named: stable `rustdoc` does not compare codes | Three patches |
| 6 | No test fails when: the comparison of a document's digest is reduced to "has a digest"; every foreign key is removed from both migrations; the index that allows one open publication for a site is dropped; the comparison that finds a build that is not deterministic is moved after the writes; a schema version that was released is changed | One patch each; all native tests held |
| 7 | Two tests cannot fail for the reason that they name: one expects 404 as the sign that a hostname is still served; one leaves out one address when it tries another tenant's identifiers | Two patches |
| 8 | A publication reads every publication of its site and, until it has found 201 that are ready, every entry of its tenant: 10,004 and 10,001 rows at 10,000 of each. Three more statements grow: the hostnames of a site, the question about a last owner, and — found by the reading of this RFC — the list of a site's publications, which walks those of the tenant's other sites | Rows read, as local D1 reports them; query plans and steps on SQLite |
| 9 | A use case relies on the count of an `ON CONFLICT … DO UPDATE … WHERE` that changed nothing, and the contract of the SQL port does not ask for it. A sentence of the delivery page — no query string changes a public answer — is true by construction and has no test | Reading; the local runtime behaves as relied on |
| 10 | A declared length of more digits than a 64-bit number holds is answered "length required"; on the address of an entry, "no body" is checked before the query, against the documented order | A native request |
| 11 | When the pointer of a site is damaged or lost in the bucket, the site cannot be published to, the stuck publication cannot be given up, and nothing writes the pointer anew | Two native tests |
| 12 | While the quick start is typed, the terminal shows the development key of that run | It happened |

Finding 11 needs something to damage the bucket first; no request of the
product does. Findings 1 to 3 need code in the repository that passes
review. Finding 8 happens in ordinary use.

The same reading found sentences of the design pages that say a little
more than the code, or otherwise. They were corrected in the pages when
this RFC was proposed, and are not part of it: what the keys of the bucket
contain, what is streamed and what is held, how a body that must not be
read is tested, what is compared when a document is served, and what
the runtime answers before a Worker runs.

## Scope

**In it.** Findings 1 to 10 and 12: the correction, and the check that
would have found it.

**Not in it.**

- **Repairing a damaged or lost pointer** (finding 11). It belongs with
  the repair of a damaged object, which is also not built: both are tools
  of the operator and are planned for the milestone *Operations*. Until
  then it is a stated limit of the design. This RFC takes two small
  steps that need no repair (part F): a pointer that is already damaged
  no longer leaves a publication that cannot end, and it no longer takes
  the overview of its whole tenant with it.
- **Changes to RFC 002**, which the same reading asked for. The architect
  makes them in RFC 002 before its first unit is handed over.
- Anything on a real account. Where this RFC relies on how D1 behaves,
  it says so, and what is shown is shown in the local runtime.

## Design

### What a user sees

Almost nothing, and that is intended: the corrections are to what holds
the design, not to what it does.

- A request whose declared length has more digits than fit: the
  interface answers 413 `body-too-large`, not 411. (The local runtime
  answers such a request itself, before any Worker; what the platform
  passes on is not known.)
- On every address, the query is checked before "this address takes no
  body", as the reference says. Both are 400, with their own sentences.
- **The quick start no longer prints the development key.** The tool
  that starts the local runtime makes the key and hands it to the
  runtime, and neither prints it. It writes the key to a file in a
  folder of the working copy that git ignores, named after the port of
  the run, readable by its user only, and prints a line that reads it
  from there, with the whole path so that it works from any folder. The
  file is removed when the run stops, if it is still that run's own. A
  key that the user gave is never written: the tool then says only that
  the variable has to be set to it. A run whose terminal is closed
  leaves its file; the key in it opens nothing, because the run that
  knew it is gone, and the next run on that port removes the file before
  it makes its own. The requests of the quick start still carry the key
  in a header, as a reader of an interface should see; what shows a
  request in full shows the key, and the page says so.
- **When the pointer of a site is missing or cannot be read**, a
  publication of that site ends as *failed*, with a code of its own,
  `pointer-unusable`, instead of staying unfinished for good. Its answer
  says what is true then: the pointer of the site is missing or cannot
  be read; the publication changed nothing; the public gets no answer
  for this site until the operator has written the pointer again; and
  publishing again fails the same way. (The answer for the other faults
  of what is stored says "the site serves what it served before", which
  would be false here.)
- **The overview of a tenant answers** in that case too. Each site says
  in a word what it serves: `nothing-yet`, `release`, or `unknown`.
  With `unknown`, the release and the generation are `null`, and the
  reference says that `null` then does not mean "nothing published
  yet".
- **The refusal to give up a publication that has begun to activate**
  no longer promises that repeating the request finishes it. It says:
  repeat its request to finish it; if that request is answered with a
  fault of what is stored, the pointer of the site cannot be read, and
  the operator has to look.
- Somebody who writes an adapter sees a changed trait (below).

### How it works

#### A. A proof of access is bound to the stores that it was read from

Today a session is a value by itself: whoever holds one may use it with
any ports. And the ports open their stores against a key that only the
use cases can make — but they are *handed* that key with every call, and
an implementation can pass it on. Both are corrected by one idea: **a
proof of access opens the stores that it was read from, and no others.**

1. **The ports hand out a store sealed, and no key travels.**
   `fn published(&self) -> Sealed<'_, Self, Self::Bucket>`, and the same
   for the registry and the tenant data. Only `teigdeig-app` can open a
   `Sealed`. Making one needs the store itself and the ports that it
   belongs to, and its type names those ports: what one implementation
   sealed is not what another did, so it cannot be passed on as one's
   own. `UseCaseKey` is removed.
2. **A session carries the ports that it was opened on.**
   `TenantSession<'p, P>` holds `&'p P`, with private fields. A use case
   takes the session and no ports beside it:
   `authoring::save_revision(&session, entry, …)`. Nothing is left that
   could be paired wrongly: a session that was opened on ports of
   somebody's own making reaches the stores of those ports only.
3. **The operator's proof is made the same way.** The ports say which
   principal the configuration names as the operator, sealed like a
   store; `open_operator(ports, principal)` compares, and is the one
   place that makes an `OperatorSession<'p, P>`; the use cases of the
   operator take it. The configuration of the interface no longer holds
   the operator. The decision functions of the core, `authorize` and
   `authorize_operator`, stay what they are — pure functions — and what
   they return opens nothing by itself: no use case takes it.
4. **The seal, both sessions and both makers, and nothing else, live in
   one module** of `teigdeig-app`, and their fields are private to it. A
   function that makes a session, or opens a seal, anywhere else does
   not compile — inside this crate a seal is opened through the function
   of that module only.
5. **Two use cases have no session and take the ports**, as today:
   finding the principal of a sign-in, and the tenants of a principal.
   Each answers for whatever principal it is given. They are part of
   what the sign-in is trusted with (below).
6. **Who a request acts for is made where the request signed in, and
   carries the ports that were asked.** The sign-in answers with a
   value — the principal, and the operator's session if there is one —
   whose fields are private to the file of the sign-in and which holds
   the ports that the sign-in asked. The handlers take that value and
   no ports beside it, and the value is what opens a tenant's session
   and lists a principal's tenants: for the principal that it names,
   on the ports that it holds. The handlers see no ports at all, and
   cannot ask for the session of anybody but the caller — of a
   principal that an address names, for one. So inside `teigdeig-api`
   too, nothing is left that could be paired wrongly, and no other
   file of that crate can say whom a request acts for. (Unit 003-05
   built this but for its last part: the handlers still read the
   ports and the principal from the value and pass both on. The
   development team saw what that leaves open. The last part is a
   step of unit 003-06.) (Added by the review of unit 003-05. The
   development team found that every file of the crate could write
   the fields; the review found that the handlers were passed the
   ports beside the value. The type is not visible outside its crate,
   so no example from outside can try it: the compiler is seen to
   refuse it once, in the review request.)

What the compiler then holds, against every crate but `teigdeig-app`:

| Attempt | For each of | The compiler says |
|---|---|---|
| Open what the ports sealed | the registry, the tenant data, the bucket, the operator | `E0624`: the method is private |
| Hand out what other ports sealed as one's own | the same four | `E0308`: another type |
| Make a session from its parts | a tenant's session, the operator's | `E0451`: the fields are private |

A small model of this design was tried before it was written down: one
attempt of each kind failed to compile with the code named, and a
session that was opened on ports which answer "owner" to everything
reached those ports only.

**What the compiler does not hold, and what does instead.** The design
pages say "the compiler says so" today. They will name five places that
are trusted, and what holds each:

| Place | Why it is trusted | What holds it |
|---|---|---|
| `teigdeig-app` | It is where a use case is written, and where a seal is opened | Review; the test that walks every operation with every role; the `policy` check that holds the digest of the module of rule 4, so that any change to it changes the check too |
| The sign-in of `teigdeig-api` | It says whom a request acts for. Whoever can name a principal can open that principal's session, and the identifier of a principal is no secret | Review; the compiler, inside the crate: only the file of the sign-in makes the value that says whom a request acts for (rule 6); the `policy` check that `open_operator`, the finding of a principal, `open_session` and the tenants of a principal are each named once in the file of the sign-in, and nowhere else (until the step of unit 003-06, the last two are each named once in the file of the handlers) |
| What implements a store or the ports | It owns the stores: the adapters, the studio Worker's `Platform`, the stand-ins of the test kit, and the examples that must not compile | Review; the `policy` check that `Ports`, the SQL port and the bucket port are implemented in the files that are listed, and nowhere else |
| The entry of a Worker | It owns the bindings of the platform | Review; the configuration, which binds nothing else; rules 3 and 4 of part B |
| The lints of the workspace | `unsafe` would undo all of the above | The `policy` check that the workspace forbids it and that every crate takes the lints of the workspace |

#### B. The `policy` gate guards what it says it guards

1. **Sources are found by what they are, not by where they lie.** Every
   check that reads Rust reads every `.rs` file of the tree outside the
   build folders. Ways of bringing in code that such a search does not
   see are refused everywhere: an attribute that sets a `path`, in any
   form; a `path` of a target in a manifest; `include!`; and a
   `build.rs`. `include_str!` and `include_bytes!` bring in text, not
   code, and are allowed in the files that are listed — today the one
   that reads the migrations for the tests.
2. **What is exempt as a test is compiled for tests only.** Every
   `mod tests`, with or without a body, must stand under `#[cfg(test)]`,
   and a file is exempt only if it is reached through such a module, or
   lies in a crate that the check of the layers lists as made for tests.
   In a file that is not exempt, the word `test` stands over the
   declaration of such a module and nowhere else: code of the product
   does not ask whether it is under test, in any form. (Added by the
   review of unit 003-04. Until then the check had lists of forms —
   the attribute of a test, a `cfg` that names `test`, `cfg!`, an
   import under another name — and each review found forms that were
   on none: last a `cfg` that `cfg_attr` hands over, and
   `cfg_select!`. Built in unit 003-05.) And code of the product is
   compiled on no other condition either: `cfg` stands in no form but
   that one, there is no `debug_assert`, and a crate of the product
   declares no feature. The code that the tests run is then the code
   that is built for a Worker, but for what the two builds themselves
   differ in. (Added by the review of unit 003-05, after the
   development team named the way through a feature. The tree has none
   of the three today. Built in unit 003-06.)
3. **A binding is named where it is listed, as often as it is listed.**
   A name is counted where it stands as a method or at the end of a
   path — after a point or after `::` — because as a bare word it is
   also the name of ordinary things. In the sources of the Workers
   outside the adapters, the names that open a database of the
   platform, and the names of every method of such a database, never
   stand so; the method that runs SQL as text stands so in the probe
   only. The lists are read from one version of the runtime's crate,
   and the check fails when the tree builds with another, until they
   were read again. For each Worker the check holds which
   names of bindings stand in which file and how often — the public
   Worker names its bucket once — written from the trunk as it is when
   the unit is built, and shown in its review request. The count is
   brittle on purpose: one more use is a change that somebody must
   make to the check.
4. **A Worker has one configuration file.** Any other file whose name
   begins with `wrangler.`, in any spelling of upper and lower case,
   anywhere in the tree, fails. (A deployment tool is said to prefer
   `wrangler.json` to the file that is checked; that was read in the
   tool's source on 2026-12-31 and not tried. The check does not depend
   on whether it is true.)
5. **Every alternative of a pattern that forbids is written with the
   sample that it must catch**: a pattern becomes a list of pairs. The
   self-test plants each sample in a tree, runs the check, and fails
   unless the sample is reported — and is no longer reported when its
   own alternative is left out. An alternative without a sample cannot
   be written; two alternatives that catch each other's sample fail.
6. **Every line that reports a problem is reached by a case.** The
   self-test follows its own run and fails for a reporting line —
   whether it adds one problem or returns a list of them — that no case
   reached.
7. **Each part that the review's scripts found unnoticed gets its
   sample, or is removed.** Nothing of a rule is left that no case
   needs.
8. **A check that reads Rust reads the words that the compiler reads**,
   not lines: without comments, with every string emptied, and with a
   raw name as the name. A line of text is fooled by a comment between
   two words, by a line that is broken, and by a line that begins like
   a comment inside another comment. This holds for every rule that
   forbids something in Rust: also for where a proof is made, where SQL
   is run as text, and where a test stands. (Added by the review of
   unit 003-02, which built the reader for rules 1 to 3; the older
   rules follow in unit 003-03.)
9. **A macro is defined in the files that are listed** — three today.
   A reading of words does not expand a macro, so what a macro puts
   together out of pieces passes every rule above: a `path`, an
   `include!`, the name of a method, the implementation of a port.
   Each of the four was tried in the review of unit 003-02, and each
   needs a macro of our own. So the places where one can be written are
   few, named, and read in review. (Added by the same review.)

The pin of the module of rule A.4, and the lists of where a session is
opened and where a port is implemented, are rules of the same gate.
They are written in part A because they come with it.

#### C. An example that must not compile names its error

`rustdoc` cannot be asked for an error code on the stable compiler. The
examples become examples of the test kit — files of their own, each
with a line in the manifest that asks for a feature which nothing
switches on, so that no ordinary build, lint or test compiles them.
Each begins with the code that it expects and a phrase of the message,
and marks the lines where an error may be. A step of the `test` gate
checks each one with that feature, and fails unless the compiler
refuses it with at least one error, and every error that it reports has
that code, that phrase, and a marked line. The step is a tool of the
project, in Python like the others; no dependency is added. The three
examples that exist become such files; the attempts of part A join them
with part A.

#### D. A check for each claim that had none

One test or check for each line of findings 6, 7 and 9. Each is shown to
fail with the defect that the review planted. Each also says what it
must see, so that it cannot pass for another reason:

| Claim | The check | It must see |
|---|---|---|
| A document with another digest fails verification | A native test that puts a document of the same size and another content in the store, digest and all | The failure that says "has another digest" |
| A row of one tenant cannot reference a row of another | A native test that compares the foreign keys of each table with a written list, and tries a reference across tenants for each key that carries the tenant with another column; for a key of one column, a reference to a row that is not there. (That a reference to a row that is not there is refused is a promise of the SQL port already, asked of the stand-in and of the adapter) | That the refusal is of a foreign key, and beside each refused insert one that differs only in the reference and succeeds |
| A site has one open publication | A native test that tries the second insert against the index itself: a plain insert, because the statement of the catalogue refuses by its own condition and never reaches the index | The two columns of the index in the refusal, and a second publication that succeeds once the first has ended |
| A build that is not deterministic writes nothing | A native test | The failure `not-deterministic`, and no write in the record of the stand-in |
| A released version of a schema never changes | A native test writes each released version in a fixed form — every member taken apart by name, so that a member that is added later changes the form — and compares it with a file in the repository; the check of releases holds the digest of each such file, beside those of the migrations, and at a release every such file is listed, as every migration is | A listed file whose version is not in the code fails |
| A hostname that is not listed is still served | The test publishes first | The document, with 200 |
| Another tenant's identifiers are not found | The test tries every operation, and leaves none out | That it tried as many as there are operations |
| No query string changes a public answer | A case of the end-to-end gate: the delivery crate is never given a query, so only a request to the Worker can show it | The same status, bytes and headers with and without |
| Changing a role says that nothing changed when the last owner would be lost | A promise of the SQL port, and a case of the end-to-end gate | — |

#### E. The work of a statement does not grow with what is stored

1. `INSERT_PUBLICATION` asks its two questions — is one open, was the
   key used — separately, each by an index that exists; the first keeps
   the condition of its index word for word. `FREEZE_INPUTS` finds the
   entries that are ready by an index that holds only those. The list of
   a site's publications and the hostnames of a site are read by an
   index of the site. The question about a last owner asks whether
   another owner exists, by an index that holds owners only, and counts
   nobody.
2. The new indexes come in one new migration for each database. No
   released migration changes.
3. **A test measures every statement of the catalogue.** The statements
   are run in two worlds. The second has ten times as many rows in
   every table — other tenants and other sites included — and both have
   more than every limit of a list. What a statement is *meant* to read
   is the same in both: as many entries marked ready, as many inputs of
   a publication. Each statement is run in the case that is written
   beside it, in which it reads most — the only owner of a tenant made
   something else, among ten times as many members who are not owners;
   a publication and a going back for the freezing of inputs — and the
   test checks what the statement changed or returned, so that it
   measured the case that it names. Where no use case can make such a
   world — a tenant has one site today — the test writes the rows
   itself. For each statement, the steps that SQLite reports for it are
   compared: in the larger world at most one tenth more. A statement of
   the catalogue that the test does not run fails it.

What D1 itself counts as read is not part of this RFC: the adapter does
not pass that number on, and the end-to-end gate sees answers only. It
is measured in *Evidence on the real platform*.

#### F. A missing or unreadable pointer: two small steps, and what stays

Nothing repairs a pointer yet. Two things are made true without a
repair:

1. **The pointer is read when a publication is verified**, before
   activation begins, for both kinds of publication. A pointer that is
   missing, cannot be read, or names another site is then a fact about
   what is stored, like a missing object: the publication ends as
   *failed*, with the code `pointer-unusable`, and the site is not held
   by a publication that can neither finish nor be given up. A bucket
   that does not answer is no such fact: the publication stays where it
   is, as for every store that does not answer.

   This read decides nothing but whether to fail early. A publication
   that has begun to activate never passes verification again, so a
   publication cannot end as failed when its release may be served. A
   pointer that is damaged *between* verification and activation still
   leaves the publication in activation, and the refusal to give it up
   says what to do (above).
2. **The overview of a tenant answers** although the pointer of one of
   its sites cannot be read, and says `unknown` for that site.

The page of limits says what stays: the site serves nothing, and takes
no publication, until the pointer is written again by hand.

### Security

No data flows where it did not flow before, and nothing new is reachable
from outside. The change is to what stands between a mistake in the
code and a boundary:

- Part A removes two ways in which code outside the use cases could act
  on a tenant's data or on the bucket without a check that was made on
  those stores.
- Part B removes six ways in which the gate would have let such code
  through.
- The operator of the installation moves from the configuration of the
  interface to the ports. Its identifier is no secret, and the seal does
  not make it one: what keeps a handler from claiming to be the operator
  is the row about the sign-in in the table of part A, which is a
  review and a search, not the compiler.
- The threat model changes in its words, not in its threats: the row
  about proofs of access names the five places that are trusted, and
  the row about code for tests says the same of the configuration.

The development key in a file: it is the key of one run that listens on
this computer only. The file is made new for its user only, after
whatever had its name was removed without following a link; only a key
that the tool made is written; the file is removed with the run. The
folder is ignored by git, and the `policy` gate fails if it is not, or
if anything in it is tracked. Against that stands what happened: a key
printed in a terminal ends up in whatever records the terminal.

### Limits that remain

*The foundation, corrected* does not mean that nothing is left to trust.
After this RFC:

1. **Five places are held by review and by a search of the sources, not
   by the compiler**: the crate of the use cases, the sign-in, what
   implements a store, the entry of a Worker, and the lints. The table
   of part A names what holds each.
2. **A pointer that is missing or unreadable stops its site until
   somebody writes it by hand.** Nothing in the product repairs it. A
   pointer that is damaged in the moment between verification and
   activation still leaves a publication that only a repair can end.
3. **The work of a statement is measured on SQLite as the tests run
   it.** What D1 counts on the platform is not measured here.
4. **A pattern that forbids can be too narrow** in a way that no sample
   shows, and the lists of part B are as complete as their last reading.
   The checks read words and expand no macro: what a macro in one of
   the listed files puts together is seen by review only, and so is
   what a macro of a dependency does.
5. **Whether a comparison takes the same time for every input** is
   written so in the code and shown by no test.
6. **Whatever shows a request in full shows the development key**: the
   quick start no longer prints it, and cannot hide it from a tool that
   prints headers.

## Alternatives

**Keep the key, and forbid by a check that anything but an adapter
implements `Ports`.** It closes the same door with a search of the
sources, which finding 3 shows to be the weaker tool. The check is kept
as a second net.

**Brand a session by the type of its ports, and keep passing the ports.**
It stops a session of made-up ports from being used on the real ones,
and leaves two values that have to be passed together and could be
paired wrongly where two ports have one type, as in the tests.

**The key of a run in a folder of the system for such files, outside the
working copy.** Nothing that archives or synchronizes the working copy
would then see it. Not every system that the project is developed on
has such a folder, and the rule of the project is that nothing is
written outside the working copy. The file holds the key of a run that
is over as soon as it matters.

**The requests of the quick start read their headers from a file**, so
that no key is in a shell variable either. A reader of an interface
should see what a request carries; a header that is hidden in a file
teaches less, and the key that it hides is one of a run on this
computer.

**`trybuild` for the examples that must not compile.** It is the usual
tool and compares the whole message. It adds about fifteen crates for
tests, and its files change with every compiler. A code and a phrase are
what the design claims; the pinned compiler makes them stable.

**Repair the pointer now.** A pointer that is written anew must get a
generation that was never used, and today only the pointer knows its
generation. A correct repair therefore changes where generations come
from, which is a change to activation itself. That deserves a design of
its own, with the other tools of the operator.

## Acceptance criteria

1. Each attempt of part A's table, for each thing that it names, fails
   to compile with its code. *Shown by* the step of part C.
2. No use case takes ports beside a session, and no handler takes
   ports beside the value of rule A.6; `UseCaseKey` does not exist;
   the configuration of the interface holds no operator. *Shown by*
   reading, and by the build.
3. Ports of somebody's own making, with stores of their own, give a
   session that reaches those stores only. *Shown by* a native test that
   looks at the real stores afterwards.
4. Each of the six patches of finding 3 makes the `policy` gate fail —
   the first of them against the module of rule A.4 as it is after part
   A. So does each further form that parts A and B name: `include!`, a
   `build.rs`, a `path` in a manifest, a `mod tests` with a body, a
   configuration file in other letters, a second place that opens a
   session, a port that is implemented in a file that is not listed, a
   crate that does not take the lints of the workspace; a name that
   stands on a line which begins like a comment, inside another
   comment; and each of the four things that a macro outside the listed
   files puts together. *Shown by* a case of the self-test for each.
5. Leaving out any one alternative of a forbidding pattern, or the case
   of any one reporting line, fails the self-test. *Shown by* the
   self-test itself.
6. An example that must not compile and compiles, or fails with another
   code or on a line that is not marked, fails the `test` gate. No other
   gate compiles such an example. *Shown by* planted examples.
7. Each check of part D fails with its planted defect, for the reason
   in its last column, and passes without. *Shown* defect by defect,
   under *Evidence* below.
8. No statement of the catalogue does more than one tenth more steps in
   a world ten times as large, in the case in which it reads most, and
   every statement is measured. *Shown by* the test of part E, and by
   planting each of the five statements as it is today.
9. The two migrations that were released are unchanged. *Shown by* the
   `release` check.
10. The interface answers 413 to a length that does not fit; the query
    is checked before the body on every address. *Shown by* native
    tests.
11. A publication of a site whose pointer is missing, unreadable or
    another site's ends as *failed* with `pointer-unusable`, and its
    answer does not say that the site serves anything; a bucket that
    does not answer at that read leaves the publication in verification;
    the tenant's overview answers, with `unknown` for that site. *Shown
    by* native tests, and by a case of the end-to-end gate, which
    damages a pointer.
12. Neither tool that starts the local runtime prints the development
    key. The file is made for its user only, only for a key that the
    tool made, named after its port, and is gone after the run; its
    folder is ignored. *Shown by* a case of the end-to-end gate that
    runs the tool, a case of the `policy` gate, and walking the page.
13. Every sentence of the documentation that findings 1 to 12 touch —
    the design pages, the reference of the interface, the quick start,
    the requirement pages — says what holds after this RFC. Each unit
    corrects the sentences that it makes untrue, the notes included
    that were added when this RFC was proposed. *Shown by* the
    architect's reading at each unit, and sentence by sentence at the
    last.
14. All eight gates hold, here and in continuous integration, on the
    commit of each unit.

## Units

One at a time, in this order. The order is the plan of the work; two
units also build on the one before: 003-04 needs the step and the files
of 003-03, and 003-05 needs the seal of 003-04.

| Unit | Delivers |
|---|---|
| 003-01 | Part D: a check for each claim that had none. No code of the product changes |
| 003-02 | Part B, rules 1 to 7, with the checks of where a port is implemented and of the lints |
| 003-03 | Part C: the step of the `test` gate, and the three examples that exist as files |
| 003-04 | Part A, rule 1: the stores come out of the ports sealed. No use case changes what it takes |
| 003-05 | Part A, rules 2 to 5: sessions that carry their ports; the operator on the ports, and the operator's session; the module of rule 4 with its pin; where a session is opened |
| 003-06 | Part E: the statements, the two migrations, the test that measures |
| 003-07 | Part F; the two answers of the interface; the development key in a file, with the quick start |

Part A is recorded as decision record 0020; the records that it changes
— 0010, 0013 — point to it, and 0015 gets the new step of the `test`
gate with unit 003-03.

## Risks and open questions

1. **Rules 2 to 5 of part A change what every use case takes.** It is
   mechanical, and wide. Known obstacles, found by reading: the test
   kit keeps the operator's proof beside the world that a session would
   borrow from, and hands sessions back out of closures; the values of
   a caller and of a session are compared and printed by derived code
   today; the operator is read from the configuration of the interface
   in development only. *The unit stops and asks* if a use case needs
   two sessions at once, a session where it has none today, or a
   session that outlives the request that opened it.
2. **The measure of part E is the steps that SQLite reports**, natively.
   D1 is SQLite, and its planner need not be the version of the test.
   The platform itself is measured in *Evidence on the real platform*.
3. **The lists of parts A and B have to be kept**: the names that reach
   a binding, when the crate of the runtime changes; the files that may
   implement a port; the digest of the module of rule A.4. Each is a
   list that fails when the code moves, which is its purpose, and none
   can show that it is complete. *The architect reads the names against
   the crate at each update of its pinned version.*
4. **Whether the compiler reports each attempt of part A with the code
   that the table names, and nothing else**, is known from a small model
   and not from the real crates. *If an attempt is refused with another
   code, the unit asks: the table is corrected, not the example bent.*
5. **The new code `pointer-unusable` and the word that a site serves
   are additions to the interface for programs**, which is `v0` and
   promises nothing. They are written into its reference by the unit
   that builds them.

## Evidence

*Not implemented yet.*
