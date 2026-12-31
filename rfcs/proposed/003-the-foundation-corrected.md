# RFC 003 — The foundation, corrected

**Status.** Proposed
**Tracks.** The milestone *The foundation, corrected*. Requirements
F-TEN-4, F-CNT-2, Q-SEC-1, Q-SEC-2, Q-ENG-3, Q-ENG-8 and Q-ENG-9;
decision records 0010, 0013 and 0015; the claims of the design pages that are named below.
**Touches.** `teigdeig-app` (the ports, the sessions, the catalogue of
statements), `teigdeig-api`, `teigdeig-port-contracts`, `teigdeig-testkit`,
the adapters, both Workers; one new migration for each database; the
checks of the `policy` gate and their self-test; a new step of the `test`
gate; the tool that starts the local runtime; the design pages.

## Summary

The development team read the foundation as the people who have to build
on it, ran it, and tried to make it break its own claims (unit 001-01).
No request to the running product reached another tenant's data or
anything unpublished. But some claims of the design are held by less
than the documents say: two of the three things that "the compiler keeps
shut" can be opened by a crate that implements the ports; the `policy`
gate passes with six kinds of the violation that it guards against in
place; eight tests or checks cannot fail for the reason that they name;
and statements of a publication read more as a tenant stores more.
This RFC proposes the correction of each, and for each the check that
would have found it. A reviewer who did not write it read this RFC
against the code before it was proposed; what that reading changed is in
the design below.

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
| 9 | A use case relies on the count of an `ON CONFLICT … DO UPDATE … WHERE` that changed nothing, and the contract of the SQL port does not ask for it | Reading; the local runtime behaves as relied on |
| 10 | A declared length of more digits than a 64-bit number holds is answered "length required"; on the address of an entry, "no body" is checked before the query, against the documented order | A native request |
| 11 | When the pointer of a site is damaged or lost in the bucket, the site cannot be published to, the stuck publication cannot be given up, and nothing writes the pointer anew | Two native tests |
| 12 | While the quick start is typed, the terminal shows the development key of that run | It happened |

Finding 11 needs something to damage the bucket first; no request of the
product does. Findings 1 to 3 need code in the repository that passes
review. Finding 8 happens in ordinary use.

The same reading found sentences of the design pages that say a little
more than the code, or otherwise. They are corrected in the pages with
this proposal, and are not part of this RFC: what the keys of the bucket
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
  steps that need no repair (part F): a damaged pointer no longer leaves
  a publication that cannot end, and it no longer takes the overview of
  its whole tenant with it.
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
- **The quick start no longer shows the development key.** When the tool
  makes the key of a run, it writes it to a file inside the working
  copy, in a folder that git ignores, readable by its user only, and
  prints a line that reads it from there, with the whole path so that it
  works from any folder. The file is removed when the runtime stops. A
  key that the user gave is never written. A run that is killed leaves
  the file; its key opens nothing, because the run that knew it is gone,
  and the next run makes a new file or refuses to start over one that it
  cannot replace.
- When the pointer of a site is damaged or lost, the overview of the
  tenant still answers, and says of that site that what it serves cannot
  be read. A publication of that site ends as *failed*, with the code
  for what is stored and is not what it should be, instead of staying
  unfinished for good.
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
   for the registry, the tenant data, and the principal that the
   configuration names as the operator. Only `teigdeig-app` can open a
   `Sealed`. Making one needs the thing itself and the ports that it
   belongs to, and its type names those ports: what one implementation
   sealed is not what another did, so it cannot be passed on as one's
   own. `UseCaseKey` is removed.
2. **A session carries the ports that it was opened on.**
   `TenantSession<'p, P>` holds `&'p P`, with private fields. A use case
   takes the session and no ports beside it:
   `authoring::save_revision(&session, entry, …)`. Nothing is left that
   could be paired wrongly: a session that was opened on ports of
   somebody's own making reaches the stores of those ports only.
3. **The operator's proof is made the same way.**
   `open_operator(ports, principal)` compares the principal with the one
   that the ports seal, and is the one place that makes an
   `OperatorSession<'p, P>`; the use cases of the operator take it. The
   decision functions of the core, `authorize` and `authorize_operator`,
   stay what they are — pure functions — and what they return opens
   nothing by itself: no use case takes it.
4. **Both makers, and nothing else, live in one module** of
   `teigdeig-app`, and the fields of both sessions are private to it. A
   function that makes a session anywhere else does not compile.
5. **The use cases that have no session** — the tenants of a principal,
   recording a principal's sign-in — take the ports, as today.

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
| `teigdeig-app` | It is where a use case is written, and where a sealed store is opened | Review; the test that walks every operation with every role; the `policy` check that holds the digest of the module of the makers, so that any change to it changes the check too |
| The sign-in of `teigdeig-api` | It says whom a request acts for. Whoever can name a principal can open that principal's session | Review; the `policy` check that `open_operator` is named in the file of the sign-in only, and `open_session` in one function of the handlers |
| What implements a store or the ports | It owns the stores: the adapters, the studio Worker's `Platform`, and the stand-ins of the test kit | Review; the `policy` check that `Ports`, the SQL port and the bucket port are implemented in the files that are listed, and nowhere else |
| The entry of a Worker | It owns the bindings of the platform | Review; the configuration, which binds nothing else; rules 3 and 4 of part B |
| The lints of the workspace | `unsafe` would undo all of the above | The `policy` check that the workspace forbids it and that every crate takes the lints of the workspace |

#### B. The `policy` gate guards what it says it guards

1. **Sources are found by what they are, not by where they lie.** Every
   check that reads Rust reads every `.rs` file of the tree outside the
   build folders. Three ways of bringing in code that such a search does
   not see are refused everywhere: an attribute that sets a `path`, in
   any form; `include!`; and a `build.rs`.
2. **What is exempt as a test is compiled for tests only.** Every
   `mod tests`, with or without a body, must stand under `#[cfg(test)]`,
   and a file is exempt only if it is reached through such a module.
3. **A binding is named where it is listed, as often as it is listed.**
   For each Worker the check holds which names of bindings and of the
   methods that reach them its sources may contain, in which file, and
   how many times: the public Worker names its bucket once, and no
   database, in any form of a call. Outside the adapters, the method
   that runs SQL as text, and the methods that prepare or execute a
   statement, fail as words.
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
7. **The parts that the review's scripts found unnoticed are sifted**:
   each of them gets a case, or is named in the review request as no
   part of a rule, with the reason.

The pin of the makers' module, and the lists of where a session is
opened and where a port is implemented, are rules of the same gate.
They are written in part A because they come with it.

#### C. An example that must not compile names its error

`rustdoc` cannot be asked for an error code on the stable compiler. The
examples become examples of a crate — files of their own, behind a
feature that nothing switches on, so that no ordinary build, lint or
test compiles them. Each begins with the code that it expects, a phrase
of the message, and a mark on the line where the error must be. A step
of the `test` gate checks each one with that feature and fails unless
the compiler reports exactly one error, with that code and phrase, on
that line. The step is a tool of the project, in Python like the
others; no dependency is added. The attempts of part A become such
files, beside the statement that cannot be made from text.

#### D. A check for each claim that had none

One test or check for each line of findings 6, 7 and 9. Each is shown to
fail with the defect that the review planted. Each also says what it
must see, so that it cannot pass for another reason:

| Claim | The check | It must see |
|---|---|---|
| A document with another digest fails verification | A native test that puts a document of the same size and another content in the store, digest and all | The failure that says "has another digest" |
| A row of one tenant cannot reference a row of another | A native test that compares the foreign keys of each table with a written list, and tries a reference across tenants for each. A promise of the SQL port — a reference to a row that is not there is refused — asked of the stand-in and of the adapter | The name of the constraint in the refusal, and beside each refused insert one that differs only in the reference and succeeds |
| A site has one open publication | A native test that tries the second insert against the index itself | The same |
| A build that is not deterministic writes nothing | A native test | The failure `not-deterministic`, and no write in the record of the stand-in |
| A released version of a schema never changes | A native test writes each released version in a fixed form and compares it with a file in the repository; the check of releases holds the digest of each such file, beside those of the migrations | — |
| A hostname that is not listed is still served | The test publishes first | The document, with 200 |
| Another tenant's identifiers are not found | The test tries every operation, and leaves none out | That it tried as many as there are operations |
| No query string changes a public answer | A native test | The same bytes and headers with and without |
| Changing a role says that nothing changed when the last owner would be lost | A promise of the SQL port, and a case of the end-to-end gate | — |

#### E. The work of a statement does not grow with what is stored

1. `INSERT_PUBLICATION` asks its two questions — is one open, was the
   key used — separately, each by an index that exists. `FREEZE_INPUTS`
   finds the entries that are ready by an index that holds only those.
   The list of a site's publications and the hostnames of a site are
   read by an index of the site. The question about a last owner asks
   whether another owner exists, and counts nobody.
2. The new indexes come in one new migration for each database. No
   released migration changes.
3. **A test measures every statement of the catalogue.** The statements
   are run in two worlds. The second has ten times as many rows in
   every table — other tenants and other sites included, and members
   who are owners — and both have more than every limit of a list.
   What a statement is *meant* to read is the same in both: as many
   entries marked ready, as many inputs of a publication. Where no use
   case can make such a world — a tenant has one site today — the test
   writes the rows itself. For each statement, the steps that SQLite
   reports for it are compared: in the larger world at most one tenth
   more. A statement of the catalogue that the test does not run fails
   it.

What D1 itself counts as read is not part of this RFC: the adapter does
not pass that number on, and the end-to-end gate sees answers only. It
is measured in *Evidence on the real platform*.

#### F. A damaged or lost pointer: two small steps, and what stays

Nothing repairs a pointer yet. Two things are made true without a
repair:

1. **The pointer is read when a publication is verified**, before
   activation begins. A pointer that is missing, cannot be read, or
   names another site is then a fact about what is stored, like a
   missing object: the publication ends as *failed*, and the site is
   not held by a publication that can neither finish nor be given up.
   A pointer that is damaged *between* verification and activation
   still leaves the publication in activation; the sentence that
   refuses to give it up says so, instead of promising that repeating
   the request finishes it.
2. **The overview of a tenant answers** although the pointer of one of
   its sites cannot be read, and says so for that site.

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
- Putting the operator of the installation on the ports gives nobody
  more than before: the interface had that value already. It is sealed,
  so that a handler cannot ask the ports who the operator is and then
  claim to be them.
- The threat model changes in its words, not in its threats: the row
  about proofs of access says which three places are trusted, and the
  row about code for tests says the same of the configuration.

The development key in a file: it is the key of one run that listens on
this computer only. The file is created new, never through a link, and
readable by its user only; only a key that the tool made is written;
the file is removed with the run. The folder is ignored by git, and the
`policy` gate fails if it is not, or if anything in it is tracked.
Against that stands what happened: a key printed in a terminal ends up
in whatever records the terminal.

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
2. No use case takes ports beside a session; `UseCaseKey` does not
   exist. *Shown by* reading, and by the build.
3. Ports of somebody's own making, with stores of their own, give a
   session that reaches those stores only. *Shown by* a native test that
   looks at the real stores afterwards.
4. Each of the six patches of finding 3 makes the `policy` gate fail —
   the first of them against the module of the makers as it is after
   part A. So does each further form that part B names: `include!`, a
   `build.rs`, a `mod tests` with a body, a configuration file in other
   letters. *Shown by* a case of the self-test for each.
5. Leaving out any one alternative of a forbidding pattern, or the case
   of any one reporting line, fails the self-test. *Shown by* the
   self-test itself.
6. An example that must not compile and fails with another code, on
   another line, or with a second error, fails the `test` gate. No
   other gate compiles such an example. *Shown by* planted examples.
7. Each check of part D fails with its planted defect, for the reason
   in its last column, and passes without. *Shown* defect by defect,
   under *Evidence* below.
8. No statement of the catalogue does more than one tenth more steps in
   a world ten times as large, and every statement is measured. *Shown
   by* the test of part E, and by planting each of the five statements
   as it is today.
9. The two migrations that were released are unchanged. *Shown by* the
   `release` check.
10. The interface answers 413 to a length that does not fit; the query
    is checked before the body on every address. *Shown by* native
    tests.
11. A publication of a site whose pointer is missing, unreadable or
    another site's ends as *failed*; the tenant's overview answers.
    *Shown by* native tests, and by the end-to-end gate, which damages
    a pointer.
12. No command of the quick start shows the development key. The file
    is made new, for its user only, only for a key that the tool made,
    and is gone after the run; its folder is ignored. *Shown by* tests
    of the tool, a case of the `policy` gate, and walking the page.
13. Every sentence of the design pages that findings 1 to 12 touch says
    what holds after this RFC. *Shown by* the architect's reading at the
    last unit, sentence by sentence.
14. All eight gates hold, here and in continuous integration, on the
    commit of each unit.

## Units

One at a time, in this order.

| Unit | Delivers | Depends on |
|---|---|---|
| 003-01 | Part D: a check for each claim that had none. No code of the product changes | — |
| 003-02 | Part B, rules 1 to 7, with the checks of where a port is implemented and of the lints; part C | 003-01 |
| 003-03 | Part A, rule 1: what the ports hand out is sealed, the operator included. No use case changes what it takes | 003-02 |
| 003-04 | Part A, rules 2 to 5: sessions that carry their ports, the operator's session, the module of the makers with its pin, where a session is opened; the pages *Tenancy*, *Architecture*, *Security* and *Testing* say what holds | 003-03 |
| 003-05 | Part E: the statements, the two migrations, the test that measures | 003-04 |
| 003-06 | Part F; the two answers of the interface; the development key in a file, with the quick start | 003-05 |

**On acceptance**, the architect records part A as a decision record of
its own, and the records that it changes — 0010, 0013 — point to it;
0015 gets the new step of the `test` gate. The handoff, with a file for
each unit, is written then.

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
3. **Whether D1 enforces foreign keys as the stand-in does** is asked of
   the adapter in the local runtime by the new promise. If it does not,
   the unit stops: the design relies on it.
4. **The lists of part B have to be kept**: the names that reach a
   binding, when the crate of the runtime changes; the files that may
   implement a port; the digest of the makers' module. Each is a list
   that fails when the code moves, which is its purpose, and none can
   show that it is complete. *The architect reads the names against the
   crate at each update of its pinned version.*
5. **A pattern can still be too narrow in a way that no sample shows.**
   The self-test proves that every alternative is needed, not that the
   alternatives are enough.
6. **Step 1 of part F moves a read of the pointer before activation.**
   The order of activation — read, confirm the state, replace on
   condition — is the argument against a delayed writer, and is not
   changed: the new read decides nothing but whether to fail early.
   *The unit says so in the code, and the tests of a delayed writer are
   run with their planted defects again.*

## Evidence

*Not implemented yet.*
