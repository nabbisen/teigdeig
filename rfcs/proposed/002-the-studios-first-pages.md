# RFC 002 — The studio's first pages

**Status.** Proposed
**Tracks.** Milestone *The studio's first pages*. Requirements F-IDN-3,
F-IDN-6, F-EDT-1, F-EDT-2, F-EDT-4, F-UI-1 to F-UI-6, F-AUD-1, F-AUD-2,
Q-SEC-3 to Q-SEC-5, Q-UND-1 to Q-UND-12, Q-ACC-1 to Q-ACC-3, Q-ACC-10,
Q-LNG-1 to Q-LNG-4, Q-LNG-6 to Q-LNG-9, Q-OPS-1.
**Touches.** `teigdeig-api` and a new crate for pages; the registry and
the tenant data (one new migration each); the studio Worker; the
end-to-end gate; new pages of the book.

This RFC is a proposal. It changes a security boundary — it brings
sessions and the first requests that a browser sends by itself — so its
acceptance needs the owner's word. Its open questions are listed at the
end.

**Revised on 2026-12-31**, after the owner's first review. The owner
decided the languages (English and Japanese) and the level of
accessibility (WCAG 2.2, level AA), and asked for accessibility and the
experience of use to be thought through further, for people of every
kind. The requirements that came of it are in the book — *The people*,
and *The interface for people*, with the rules Q-UND-1 to Q-UND-13. This
RFC now says how the first pages keep them. What changed in substance:
the shape of every page, the words, how an outcome is shown, the time
limits of a session (the first proposal did not conform to the
standard), what happens to typed text when a session has ended, how text
of a tenant is shown inside a page, and how conformance is shown — which
needs a person.

## Summary

Today only a program can use the studio. After this RFC a member signs in
with a browser, sees the tenants they belong to, writes an entry, marks it
ready, publishes, looks at the history, and takes a release back — in two
languages, with a keyboard alone if they wish.

With the first pages come the things that every later page stands on:
sessions, protection against forged requests, a record of every change,
a catalogue of messages, and accessibility that is checked by a gate.

The sign-in stays the one for development. The release of this milestone
still must not be deployed.

## Why

- The people teigdeig is for are not developers. Until there are pages,
  nothing of the product can be shown to them, and nothing about its
  usability can be learned.
- Sessions, forged requests and the record of changes are where an
  application for many tenants is most often wrong. They should be built
  once, early, and reviewed on their own — not together with the first
  real sign-in.
- Accessibility and languages are cheap on the first page and expensive on
  the fiftieth.

## Scope

**In it.**

- Sessions, a sign-in page for development, signing out.
- Protection of every changing request against forgery.
- A record of every change, and a page where owners read it.
- Pages for what the interface for programs can do today: tenants,
  entries, revisions, marking ready, publishing, history, serving a
  release again, members.
- A catalogue of messages in two languages, and the choice of language.
- Accessibility checks in the gates.

**Not in it.**

- Real sign-in, invitations, removing a member: milestone *Identity and
  membership*.
- Pages for operators: milestone *Operations*. Operators keep the
  interface for programs.
- Any new capability of content or publication. The pages show what
  exists.
- Scripts in the browser. Every page works without any, and this
  milestone ships none.

## Design

### What a user sees

**The rules** are the requirements Q-UND-1 to Q-UND-12: one name for one
thing; a page says where the person is; a control says in words what it
does; before an act that the public will see, the page says exactly what
will change; an outcome is the first thing on the page; nothing typed is
lost; an error says what happened and what can be done; nothing hurries;
a list says whether it is complete; the same thing is in the same place;
the interface is honest; a page works without a script and is small.
Less is more: a page shows what its next step needs, and nothing else.

**The shape of every page**, in this order, the same everywhere:

1. A link that leads past everything before the content.
2. The notice of the environment: that this studio is for development
   and that nothing real belongs in it.
3. Who is signed in; the way to sign out; the choice of language and of
   the zone of time.
4. The tenant that is being worked in, by name — or that none is.
5. The ways of this tenant: entries, publishing, history, members,
   activity. Only the ones that the member may use.
6. The content: **one** main heading. If the page is the outcome of an
   act, the outcome stands directly under it.
7. Where to get help, and the identifier of the request.

The title of a page is built the same way everywhere: the outcome if
there is one, then the page, then the tenant, then the studio — *Not
published: nothing has changed — Publish — Dovre Bakery — teigdeig
studio*. It is what a screen reader says first and what a person sees
among many tabs.

There is no picture in these pages, no icon, and nothing that moves.

**The pages.**

| Page | Shows | Can be done there | Permission |
|---|---|---|---|
| Sign in | A form: the key of development, and who to be | Sign in | — |
| Your tenants | The tenants of the member | Go to one | — |
| A tenant | Its site, what is public now, what is ready and not yet public | Go on to entries, publication, members | `tenant.read` |
| Entries | The entries, by kind, with what is public and what is ready | Start a new entry | `content.read` |
| An entry | The newest revision; which revision is ready and which is public | Edit; mark a revision ready, or none | `content.read`, `content.write`, `content.mark-ready` |
| Revisions of an entry | The revisions, with author and time | Look at one | `content.read` |
| Publish | Exactly what would change for the public: entries that are new, changed, withdrawn. When nothing is marked ready, the page says that publishing would empty the site | Publish | `publication.request` |
| History | Publications and releases, newest first | Serve an earlier release again; give up a publication that is stuck; finish one that was interrupted | `publication.read`, `publication.request` |
| Members | The members and their roles | Add a member; change a role | `members.read`, `members.manage` |
| Activity | The record of changes | — | `members.manage` |

A page that a member may not see is "not found", as in the interface for
programs. A control for an act that the member may not do is not shown,
and the act is still refused on the server. Which controls to show is not
worked out by the page: it takes the permissions that the overview of the
tenant reports for the session, which are the ones that work at that
moment — for a suspended tenant, only the ones that read.

**What a page must not let a person misread.** The foundation already says
these things to programs; the pages have to say them to people:

- **A list that was cut says so.** A list holds at most 200 items and
  reports whether those are all. A page that shows a cut list says that
  there is more than it shows.
- **A publication that failed never looks like one that succeeded.** The
  result of publishing is one of four: public now; failed, with what the
  member can do about it; failed for a reason that only the operator can
  mend; not finished yet, with the way to finish it.
- **Serving an earlier release again lasts until the next publish.** The
  page where a member goes back says so before they do, and the tenant's
  page shows when what is public is not what is marked ready.
- **An entry that was withdrawn is still in the earlier releases**, and
  serving one of them again brings it back. The page says so where an
  entry is withdrawn.

**How an outcome is shown.** A changing request answers with a redirect
to a page that shows the result, so that reloading never repeats the
change. Without scripts nothing can be announced after a page is shown,
so the outcome *is* the page: in its title, and as the first thing under
its heading. Each outcome says three things — what happened, whether
anything changed, what can be done now — and the four outcomes of
publishing are four different sentences with four different headings,
never one sentence with a different colour.

**The words.** One name for one thing, in each language. The terms are
fixed before any sentence is written with them. This table is the
architect's draft; the Japanese has **not** been read by somebody whose
language it is, and is not to be used before it has been (D-18).

| English | Japanese (draft) | Means | Never also called |
|---|---|---|---|
| tenant | テナント | The organisation that owns the content | account, workspace, organisation |
| site | サイト | What a tenant publishes to | project |
| entry | エントリー | One piece of content | post, item, page, document |
| revision | リビジョン | One saved state of an entry. It never changes | version, draft |
| save | 保存する | Store a new revision. Nothing public changes | update, submit |
| mark ready | 公開対象にする | Decide which revision the next release contains. Nothing public changes | approve, stage |
| publish | 公開する | Build a release from what is marked ready and make it what the public sees | go live, deploy, release (as a verb) |
| release | リリース | One published state of a site, kept for good | version, snapshot, build |
| serve an earlier release again | 以前のリリースに戻す | Make an earlier release what the public sees. No entry changes | roll back, restore, undo |
| history | 公開履歴 | The publications and releases of a site | log |
| activity | 操作履歴 | The record of who changed what | audit, log |
| member | メンバー | A person who belongs to a tenant | user |
| owner, editor, publisher, viewer | オーナー, 編集者, 公開担当者, 閲覧者 | The four roles | admin |
| sign in, sign out | ログイン, ログアウト | | log on, sign on |
| public now | 公開中 | What a visitor gets at this moment | live, online |

"Draft" is not a word of the studio: a revision that is not public is
*not public*, and a revision that is not marked ready is *not marked
ready*. Those are two different things, and one word for both would be
misread.

**Addresses.** Pages live beside the interface for programs, which keeps
its addresses under `/v0`. A page names its tenant by the tenant's slug,
and an entry by its kind and its slug, as the public addresses do. A slug
is looked up first and never decides access: membership does, as today.

**Forms.** One column. A field has its name above it, and under the name
what it is for and what it may contain — also its longest length, in the
unit in which it is counted — before anything is typed. That a field must
be filled in is said in words. A field for something about the person
says so to the browser. A form that fails shows what was typed, a summary
of the problems at the top that leads to each field, and the problem at
the field, in words. A save that is based on an old revision does not
overwrite: the page shows that somebody else saved, and both texts.

**Nothing typed is lost.** Four things can come between a person and
their text, and each has an answer:

| What happens | What the person gets |
|---|---|
| The form has an error | The form again, with everything that was typed |
| Somebody else saved in the meantime | Both texts, and nothing overwritten |
| The request did not arrive | The browser still has the form. A page that was sent twice does its act once |
| **The session ended while they wrote** | The sign-in page, which says that their text is kept. After signing in: the form again with what was typed, marked as not saved yet. They read it and save |

For the last one, the studio gives what was sent back to the browser
inside the sign-in page, and takes it back with the sign-in. It is not
saved on the way: who saves must be somebody who has just signed in and
has seen what they save. A request that another site started is refused
before this, signed in or not.

A browser sends the line breaks of a form as a carriage return and a line
feed, whatever the person typed. The stored text has line feeds only, and
the core refuses a carriage return and repairs nothing. The code that
reads a form therefore undoes what the form did — that pair becomes a
line feed, and nothing else is changed — before the text is validated.
This is the decoding of a form, in one place and with its own tests, not a
repair of what somebody wrote: a carriage return that stands alone is
still refused, with its message.

**Answers.** A changing request answers with a redirect to a page that
shows the result, so that reloading never repeats the change.

### How it works

**Sessions.**

- Signing in makes a random secret of 256 bits. The browser gets it in a
  cookie; the registry stores only its digest, with the principal, the
  time of signing in, the time of the last request, and the time of
  ending.
- The cookie cannot be read by scripts, is sent only over HTTPS and only
  to the studio's own hostname, and is not sent with a request that
  another site started: `__Host-` prefix, `Secure`, `HttpOnly`,
  `SameSite=Lax`, `Path=/`.
- A session ends when the member signs out, 24 hours after signing in, or
  after a time without a request — whichever comes first. That time is 60
  minutes, and **the person can choose 10 hours instead when they sign
  in**, on a computer that is their own. Ending is a fact in the
  registry, not the absence of a cookie.
- **Why these numbers.** The standard does not allow a limit of time that
  a person cannot turn off, adjust or extend (WCAG 2.2.1), unless it is
  longer than 20 hours. A warning shortly before the end, with a way to
  extend, needs a script, and the pages have none. So the short limit can
  be adjusted to ten times its length before it is met, which is what
  the standard asks, and the long limit is longer than 20 hours. The
  first form of this RFC proposed 12 hours and a fixed 60 minutes; that
  did not conform. Every page says, beside the way to sign out, after
  how long without a request the session ends.
- A session names a principal and nothing else. It holds no tenant, no
  role and no permission: those are read for every request, as today, so
  a change of a role takes effect with the next request.
- **Who is signed in becomes a value.** Today the use cases that act for a
  principal — opening a session for a tenant, listing the tenants of a
  principal — take the principal's identifier, and it is the handler's
  duty to pass the one that signed in. With a second way to sign in, that
  duty becomes a type: a proof that a principal was authenticated, which
  only the two sign-ins can make and which those use cases take instead
  of an identifier. A handler can then no more act for another principal
  than it can open a tenant without a session. The `policy` gate's check
  of where proofs are made is extended to it.
- Signing in is still the development sign-in
  (decision record 0014): outside an environment that calls itself
  `development`, no session can be made.

**Forged requests.** Three layers, each of which would be enough for the
cases it covers:

1. Only `POST` changes anything. A `GET` never does.
2. Every form carries a token that is derived from the session's secret
   and cannot be computed without it. A `POST` without the right token is
   refused before anything else of it is looked at.
3. A `POST` whose `Origin` is not the studio's own, or which the browser
   marks as coming from another site, is refused.

**The record of changes.**

- Every change writes one event: when, who, in which tenant, what kind of
  act, on what, and the few values that identify it. No content of an
  entry, and no secret, is ever in an event.
- **An event is written in the same transaction as its change.** A change
  cannot happen without its event, and an event cannot exist without its
  change. Events therefore live where their changes live: changes of
  members in the registry, changes of content and publication in the
  tenant data. The activity page reads both.
- Events are only ever added. The catalogue has no statement that changes
  or removes one, and a test says so.

**Pages.**

- HTML is made on the server, by code in a new crate that depends on the
  core and on nothing of the platform, so every page is tested natively.
- **Text is typed.** A page can be given two kinds of text only: a message
  of the catalogue, and a value from data, which is always escaped. A
  plain string cannot become part of a page. That a tenant's text is
  never executed, and that no text bypasses the catalogue, are then facts
  that the compiler checks.
- One stylesheet, served by the studio from its own module, under an
  address that contains its digest. No script, no font and no image from
  anywhere else. It knows *start* and *end* and not left and right; it
  fixes no size in pixels; it has colours for a light and for a dark
  setting, and steps aside for colours that the person's system forces;
  it never removes the outline of the focus.
- **A page is small.** The HTML of a page and the stylesheet together
  stay within 64 KiB before compression — a working number, to be set
  again when the first pages exist. The gate measures every page.
- The content security policy allows the studio's own stylesheet and
  forms that post to the studio, and nothing else.

**Languages.**

- Every text that a person reads is a message with an identifier, in one
  file for each language. A test fails when the languages do not have the
  same messages with the same parameters.
- The language is the person's explicit choice if they made one, otherwise
  what the browser asks for, otherwise English. The choice is on every
  page, each language under its own name: *English*, *日本語*. It is kept
  in a cookie of its own, which holds nothing but the choice, so that it
  also holds on the sign-in page. Every page states its language.
- A time is shown in the form of the language — the month as a word in
  English, year, month and day in Japanese — and says its zone. The zone
  is the person's choice, kept like the language, and UTC until they make
  one: without a script the studio cannot know the zone of a browser, and
  it does not guess from where a request comes.
- A message with a number in it has a form for each case of the language.
- **Text of a tenant inside a page** — a title, a name, a body — is not
  text of the studio. It is marked as being of unknown language until
  content carries its language, so that a screen reader does not read
  Japanese with an English voice by instruction; it sets its own
  direction from its first strong character; and it is isolated, so that
  it cannot change the order of the text around it. Identifiers are
  marked as not to be translated.

**Every request gets an identifier**, which appears in the log and on an
error page, so that a report can be matched to what happened.

### Security

New flows of data, and what answers each:

| New | Risk | Answer |
|---|---|---|
| A cookie that the browser sends by itself | Another site makes the browser act for the member | The three layers above |
| A secret in a cookie | It is stolen from the database, or read by a script | Only its digest is stored; scripts cannot read the cookie; there are no scripts |
| HTML that contains what tenants wrote | A tenant's text runs in a member's or an operator's browser | Typed text, always escaped; a policy that allows no script |
| Sessions that outlive their reason | A member whose role was taken away keeps acting | Roles are read for each request; sessions end on the server |
| A sign-in form | Guessing the key | The key has at least 32 characters; the form exists in development only. Limits on the rate come with real sign-in |
| A page for each address | A page reveals that something exists | "Not yours" and "does not exist" stay one answer, also as pages |
| Text of one member shown to another, in a page | Characters that cannot be seen, or that change the direction of text, make a name or a title read as something else | Isolation of every text of a tenant, above. For a text that names something to another person, open question 8 |
| What was typed, given back through the sign-in page | Another site prepares a text for a member to save | A request from another origin is refused first. The form that comes back says that its content is not saved and was sent before signing in |
| A cookie for the language and the zone | It is set by another site | It holds one of a fixed list of values and nothing else; a value that is not on the list is ignored |
| A session that lasts 24 hours, or 10 hours without a request | A computer left open | The long limit is the person's choice, said to be for a computer of their own. Signing out ends the session in the registry |
| An identifier of a principal passed along by a handler | A handler acts for somebody who did not sign in | The signed-in principal as a proof, above |

The threat model is updated with this RFC: the rows about forged requests
and about content that attacks its readers change from "does not apply"
to mechanisms with tests.

## Alternatives

- **An application in the browser** that calls the interface for
  programs. It needs scripts for everything, makes accessibility and the
  content security policy harder, and doubles what has to be tested. The
  server-made page is the smaller and safer thing; scripts can be added
  later where a page clearly gains from one.
- **A signed cookie that holds the session**, with nothing stored. A
  session could then not be ended on the server.
- **The record of changes written after the change**, in a second step. It
  can be lost between the two, and then the record lies.
- **The pages inside `teigdeig-api`.** They would mix two interfaces whose
  rules differ: one answers programs with problem documents, the other
  people with pages.

## Acceptance criteria

1. The journey — sign in, choose a tenant, write an entry, mark it ready,
   publish, see the history, serve the earlier release again, sign out —
   can be completed in both languages: with a keyboard alone; with a
   screen reader; enlarged to 400 %; at a width of 320 CSS pixels; with
   colours that the system forces; by speech. *Shown by* the end-to-end
   gate for the requests, and by the recorded pass by hand of criterion
   15.
2. A session has each property of the design. *Shown by* a test for each
   that fails without it: the flags of the cookie, the digest in the
   registry, both ways of expiring, the longer limit when it was chosen,
   ending by signing out, a changed role taking effect on the next
   request.
3. A `POST` without the right token, and a `POST` from another origin, is
   refused without changing anything, on every changing address. *Shown
   by* a test that walks all of them.
4. Every change writes exactly one event, in the same transaction, and no
   statement changes or removes an event. *Shown by* a test over every
   changing operation, and by the tests of the catalogue.
5. A value that a tenant wrote is escaped on every page that shows it.
   *Shown by* a test that puts markup into every field and looks at every
   page.
6. Every page, in every state that it can be in and in both languages,
   passes the checks of structure; every pair of colours that the
   stylesheet uses passes the check of contrast; every page is within its
   size. *Shown by* native tests and by the gate.
7. No page loads anything from elsewhere, and the policy forbids it.
   *Shown by* the gate.
8. Both languages have the same messages; no text of a page comes from
   outside the catalogue. *Shown by* a test, and by the types.
9. The isolation tests hold for pages as they do for the interface for
   programs: with two tenants, on every page.
10. A page cannot be misread in the four ways that the design names: a cut
    list, a failed publication, a release that is served again, an entry
    that was withdrawn. Every outcome of every act is in the title and is
    the first thing under the heading, and no two outcomes share a
    sentence. *Shown by* a native test of each page in each of those
    states.
11. A text of several lines that is typed into a form is stored with line
    feeds only, and a carriage return that stands alone is refused.
    *Shown by* a test of the form's decoding and by the journey.
12. No use case that acts for a principal takes an identifier where it
    could take the proof of signing in. *Shown by* the types, and by the
    check of the `policy` gate.
13. The studio Worker stays within its size, or its budget is raised by a
    recorded decision.
14. The threat model, the reference and the design pages of the book
    match what was built, and a page of the book describes the interface
    for people.
15. **A person** has gone through every page by the protocol that unit
    002-01 writes, and the record is in the repository: what was tried,
    with which tools in which versions, what was found, and what was done
    about it. The protocol names at least: a keyboard alone; one screen
    reader on a desktop and one on a telephone; a screen reader that is
    usual in Japan, for the Japanese pages; 400 %; 320 CSS pixels; forced
    colours; speech. *This criterion cannot be met by the development
    team alone* (D-18).
16. Text that was typed is given back after each of the four things that
    can come between a person and their text, and is saved by none of
    them without the person. *Shown by* a test of each.
17. Every term of the table of words is used for its meaning and for no
    other, in both languages, and the Japanese has been read by somebody
    whose language it is. *Shown by* a test over the catalogue for the
    words that must not be used, and by the reader's record.
18. Text of a tenant is isolated on every page that shows it: a title
    written from right to left, and a name with characters that change
    the direction, leave the text around them as it was. *Shown by* a
    native test with such texts in every field.

## Units

| Unit | Delivers | Depends on |
|---|---|---|
| 002-01 | The shell of a page: its shape, typed text, the isolation of a tenant's text, the stylesheet, the policy, the catalogue in two languages with the table of words, the choice of language and of the zone, the notice of the environment, the error pages, the identifier of a request; the checks of structure, of contrast and of size in the gate; the protocol for the pass by hand | — |
| 002-02 | Sessions: the sign-in page, the cookie, the session in the registry with both limits, signing out; the proof of signing in, taken by the use cases that act for a principal; the page *Your tenants* | 002-01 |
| 002-03 | Changing safely: the token, the check of the origin, the record of a change in the same transaction | 002-02 |
| 002-04 | Pages that read: a tenant, entries, an entry, revisions, history | 002-02 |
| 002-05 | Pages that write: the decoding of a form, a new entry, saving, marking ready; text given back after a session has ended | 002-03, 002-04 |
| 002-06 | Publishing: what would change, publish, the result, serving a release again, giving up | 002-05 |
| 002-07 | Members and activity | 002-03, 002-04 |
| 002-08 | The pass by hand, by a person, and its record; what it found, corrected; the pages of the book; the threat model | All |

The pass by hand is the last unit and should not be the first time that
a person sees a page: the person of D-18 is asked to look at the shell
of unit 002-01 as soon as it exists.

The handoff for a unit is written when the units that it depends on are
on `main`.

### Where each property is checked

Each property is checked at the cheapest level that can prove it, and for
every combination there:

| Property | Level |
|---|---|
| What an act does, what is saved, what is refused | Native tests of the use cases, as today |
| The rendered page: its structure, its labels, its texts, its escaping — every page, in both languages | Native tests of the new crate |
| Cookies, headers, redirects, the policy, the journey | The end-to-end gate, in the local runtime |
| Contrast of the colours that the stylesheet uses | A check of the gate, from the stylesheet |
| Whether it reads well; a screen reader; speech; enlarged; narrow; forced colours | By hand, by a person, before each release that changed a page, on every page |

## Risks and open questions

1. **How HTML is made.** The design needs text that is typed and escaped
   by default, checked when compiled, with few dependencies and a small
   module. Candidates: a small builder of our own; a library of templates
   that are checked at compile time; a library of components rendered on
   the server. *The architect decides by a decision record before this RFC
   is accepted*, after trying the candidates for size and for how well a
   page can be read by a reviewer.
2. **The cookie in development.** Whether browsers accept a `Secure`
   cookie with the `__Host-` prefix from `http://studio.localhost` has to
   be tried. If not, the local runtime needs HTTPS, or the development
   environment a stated exception. *Tried in unit 002-02; the architect
   decides.*
3. **The languages**: English and Japanese. *Decided by the owner on
   2026-12-31 (D-02).*
4. **The level of accessibility**: WCAG 2.2, level AA. *Decided by the
   owner on 2026-12-31 (D-13).*
5. **How structure is checked.** The pages are made by typed code, so
   most of their structure can be tested natively on what the code
   builds, before any HTML exists. A checker of the finished HTML written
   with the standard library keeps the tools free of dependencies and
   sees less than a browser's engine would; an engine in the gate sees
   more and is a large dependency. Neither sees what a person does. *The
   architect decides with unit 002-01.*
6. **The lifetimes of a session** — 24 hours; 60 minutes, or 10 hours by
   choice — follow from the standard and from having no script, not from
   evidence about use. They weigh the person who needs time against the
   computer that is left open. They are constants in one place, and they
   are decided again with real sign-in.
7. **Slugs in addresses.** Kinder to read, and a bookmark breaks when a
   slug changes. Slugs cannot change yet.
8. **Characters that cannot be seen.** The rule for stored text refuses
   control characters and odd line breaks. It accepts characters that
   change the direction of text and characters without width, which
   legitimate text in several languages needs and which can also make one
   name look like another. Refusing them, showing them, or allowing them
   only in the body of a text are the candidates. *The architect's
   proposal:* isolate every text of a tenant wherever it is shown, so
   that it cannot change what stands around it, and refuse nothing in the
   body of an entry. In a text that names something to another person —
   the display name of a member — refuse the characters that override or
   embed a direction, and the ones without width that no script needs to
   join or to part letters. Japanese needs none of them; Persian and the
   scripts of India need two, which stay allowed. *To be settled with
   unit 002-01.*
9. **Publishing an empty site.** The foundation allows it, because it is
   how a site is emptied. Whether the page asks a second time before it
   does is a question of the design of that page. *Decided with unit
   002-06.*

10. **Who makes the pass by hand, and who reads the Japanese** (D-18).
    Criteria 15 and 17 cannot be met without them. *The owner decides
    before acceptance.*
11. **What was typed, given back through the sign-in page.** The largest
    form of this milestone is an entry of 60,000 characters, which is
    within what the studio reads. Whether a browser gives so much back
    reliably has to be tried. *Tried in unit 002-05.*
12. **A zone of time without a script.** A person has to choose it from a
    list. Whether that is acceptable, or whether the tenant should have a
    zone that its members see first, is a question of the design of that
    choice. *Decided with unit 002-01.*

## Evidence

*Not implemented yet.*
