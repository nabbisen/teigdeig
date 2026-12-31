# RFC 002 — The studio's first pages

**Status.** Accepted
**Tracks.** Milestone *The studio's first pages*. Requirements F-IDN-3,
F-IDN-6, F-EDT-1, F-EDT-2, F-EDT-4, F-UI-1 to F-UI-6, F-AUD-1 (in part),
F-AUD-2, Q-SEC-3 to Q-SEC-5, Q-UND-1 to Q-UND-12, Q-ACC-1 to Q-ACC-3,
Q-ACC-10, Q-LNG-1 to Q-LNG-4, Q-LNG-6 to Q-LNG-9, Q-OPS-1.
**Touches.** `teigdeig-app` and `teigdeig-api`; a new crate for pages;
the core (one permission); the registry and the tenant data (one new
migration each); the studio Worker; one new dependency; the end-to-end
gate; new pages of the book.

It changes a security boundary — it brings sessions and the first
requests that a browser sends by itself — so its acceptance needed the
owner's word.

**Accepted on 2026-12-31.** The owner authorized the RFC and asked that
it be verified once more before it was recorded as accepted. It was read
by a reviewer who had not written it, against the code that it builds on
and against the standards that it names. **That reading found the RFC
wrong or silent in seventeen places, several of them in the protection
against forged requests**, and the text below is the corrected one. What
changed in substance against the text that the owner saw:

- **Forged requests.** The token of a form no longer comes from the
  session, because three forms have no session and a member who signs in
  again would have lost their text. The check of the origin is by exact
  origin and no longer by "site": the sites of tenants will be the
  studio's neighbours under one domain. The response headers are listed,
  one by one.
- **Once, and what was shown.** Every form carries a key, so that a form
  that is sent twice does its act once and says so truthfully. A
  publication carries what the page showed, and publishes nothing if
  that has changed.
- **Outcomes.** Every outcome that the code can produce is listed. An
  outcome is shown from the record of what happened, never from the
  address.
- **What the foundation lacks is named**: secret random bytes, a keyed
  digest, reasons as values instead of English sentences, four things to
  read, and one permission.
- **The record of changes** says what it does not record, and what "in
  the same transaction" can mean for a publication.
- **The units** are in another order: forms and their protection come
  before the first form.

The earlier revision of the same day — after the owner's first review,
which decided the languages and the level of accessibility and asked for
more thought about the people — is described in the book, in *The
people* and *The interface for people*.

## Summary

Today only a program can use the studio. After this RFC a member signs in
with a browser, sees the tenants they belong to, writes an entry, marks it
ready, publishes, looks at the history, and makes an earlier release
public again — in two languages, with a keyboard alone if they wish.

With the first pages come the things that every later page stands on:
sessions, protection against forged requests, a record of every change,
a catalogue of messages, and accessibility that is checked by a gate.

The sign-in stays the one for development. The release of teigdeig that
brings this milestone still must not be deployed for use.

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

- Forms and their protection against forgery.
- Sessions, a sign-in page for development, signing out.
- A record of every change, and a page where owners read it.
- Pages for what the interface for programs can do today: tenants,
  entries, revisions, marking ready, publishing, history, making an
  earlier release public again, members.
- A catalogue of messages in two languages, and the choice of language.
- Accessibility checks in the gates.

**Not in it.**

- Real sign-in, invitations, removing a member: milestone *Identity and
  membership*.
- Pages for operators: milestone *Operations*. Operators keep the
  interface for programs.
- Anything new that a tenant can *do* with content or publication.
- Scripts in the browser. Every page works without any, and this
  milestone ships none.

**What the foundation lacks, and this RFC adds.** The pages show what
exists, and to show it they need things that the foundation does not
have. Each is named here so that none arrives unannounced in a unit:

| Added | Where | Why |
|---|---|---|
| 32 secret random bytes, as a type that cannot be printed, logged or stored | A port, and its adapters | The random value of the foundation has 80 bits and "need not be secret" |
| A keyed digest (HMAC with SHA-256) with a comparison in constant time; the crate `hmac` | `teigdeig-api` | The token of a form. Not written by hand |
| Reasons as values: every problem and every reason of a failed publication is a value with an identifier and parameters | The use cases; the tenant data, where the reason of a failure is stored | Today they are English sentences. A page in Japanese would show them as "a value from data" |
| Reading: an entry by its kind and slug; the revisions of an entry; members with their names; what a publication would change | The use cases, the catalogue of statements | The pages need them, and no statement gives them today |
| A publication on condition: of what is public now, and of what is marked ready | The use case of publishing | So that a publication changes what the page showed, or nothing |
| A key of a form, stored with the change that it made | The record of changes | So that a form that is sent twice does its act once |
| The permission `activity.read`, held by owners | The core; [decision record 0010](../../docs/src/adr/0010-authorization.md) | Reading the record must work in a suspended tenant, where `members.manage` does not |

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
3. Who is signed in; the way to sign out, and beside it after how long
   the session ends; the choice of language and of how times are shown.
4. The tenant that is being worked in, by name — or that none is. If the
   tenant is suspended, that is said here, on every page, with what it
   means: nothing can be changed.
5. The ways of this tenant: entries, publishing, history, members,
   activity. Only the ones that the member may use. The one that the
   page belongs to is marked as the current one, for the eye and for a
   screen reader.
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
| Sign in | A form: the key of development, and who to be, as a list to choose from | Sign in | — |
| Your tenants | The tenants of the member | Go to one | — |
| A tenant | Its site, what is public now, what is marked ready and not yet public | Go on to entries, publication, members | `tenant.read` |
| Entries | The entries, by kind, with what is public and what is marked ready | Start a new entry | `content.read` |
| An entry | The newest revision; which revision is marked ready and which is public | Edit; mark a revision ready, or none | `content.read`, `content.write`, `content.mark-ready` |
| Revisions of an entry | The revisions, with author and time | Look at one | `content.read` |
| Publish | Exactly what would change for the public: entries that are new, changed, withdrawn. When nothing is marked ready, the page says that publishing would empty the site | Publish | `publication.request` |
| A publication | One publication: its outcome, in words; what it changed | Finish one that was interrupted; give up one that is stuck | `publication.read`, `publication.request` |
| History | Publications and releases, newest first | Make an earlier release public again | `publication.read`, `publication.request` |
| Members | The members and their roles | Add a member; change a role | `members.read`, `members.manage` |
| Activity | The record of changes | — | `activity.read` |

**Who may see a page** follows [decision record 0010](../../docs/src/adr/0010-authorization.md),
as the interface for programs does. A page of a tenant that the person
is not a member of is "not found", whether the tenant exists or not. A
page that a member's role does not allow says so: that this page needs
another role, and who the owners are. A control for an act that the
member may not do is not shown, and the act is still refused on the
server. Which controls to show is not worked out by the page: it takes
the permissions that the overview of the tenant reports for the session,
which are the ones that work at that moment — for a suspended tenant,
only the ones that read.

**What a page must not let a person misread.** The foundation already says
these things to programs; the pages have to say them to people:

- **A list that was cut says so.** A list holds at most 200 items and
  reports whether those are all. A page that shows a cut list says that
  there is more than it shows, and that the rest cannot be reached from
  the pages yet. Lists in parts come with *Content model and workflow*;
  until then this is a stated limit, not a silent one.
- **Making an earlier release public again lasts until the next
  publication.** The page where a member goes back says so before they
  do, and the tenant's page shows when what is public is not what is
  marked ready.
- **An entry that was withdrawn is still in the earlier releases**, and
  making one of them public again brings it back. The page says so where
  an entry is withdrawn.
- **A publication changes what the page showed, or nothing.** Between a
  page being shown and its button being pressed, another member may mark
  something else ready, or publish. The form of *Publish* therefore
  carries two things that the page showed: which release is public now,
  and a digest of what is marked ready. If either is different when the
  request arrives, nothing is published, and the member gets the page
  again with what would change *now*, and a sentence that says why.
- **A publication that did not succeed never looks like one that did.**
  Every way in which a request to publish can end has its own sentence
  and its own heading:

| How it ended | The page says | What changed |
|---|---|---|
| Published | *Published.* What is public now | The public sees the new release |
| Not published: what would be published has changed | What would change now. Look, and publish again | Nothing |
| Not published: the content | Which entry, which field, what is wrong with it | Nothing |
| Not published: given up | Who gave it up, and when | Nothing |
| Not published: a fault that only the operator can mend | That it is not the member's content, and the identifier to pass on | Nothing |
| Not finished | That it stopped on the way, that the public still sees the release before it, and the button that finishes it | Nothing yet |
| Not started: another publication of this site is not finished | Which one, with a link to it | Nothing |
| Published already | That this form was sent before, and its outcome then | Nothing more |
| An earlier release made public again | Which release is public now | The public sees that release |
| An earlier release made public again, and it already was | That nothing changed | Nothing |

**How an outcome is shown.** A request that changes something answers
with a redirect to a page that shows the result, so that reloading never
repeats the change. Without scripts nothing can be announced after a
page is shown, so the outcome *is* the page: in its title, and as the
first thing under its heading. Each outcome says three things — what
happened, whether anything changed, what can be done now — and no two
outcomes share a sentence.

**An outcome is shown from the record of what happened**, never from the
address alone. The redirect names the record — the publication, or the
event of the change — and the page shows an outcome only if that record
exists, belongs to this tenant and was made by the person who is signed
in. An address that somebody made up shows the page without any outcome;
it cannot show "Published".

Two answers are not redirects, and are named so that nobody builds them
as one: a form with an error is answered with the form itself, and a
form that arrives without a session is answered with the sign-in page
(below).

**The words.** One name for one thing, in each language. The terms are
fixed before any sentence is written with them. This table is the
architect's draft. The Japanese has **not** been read by somebody whose
language it is, and is not to be used before it has been (D-18). Four
terms are marked: the independent reading doubted them, and the reader
of D-18 is asked about them first.

| English | Japanese (draft) | Means | Never also called |
|---|---|---|---|
| tenant ⚑ | テナント ⚑ | The organisation that owns the content | account, workspace |
| site | サイト | What a tenant publishes to | project |
| kind | 種類 | What sort of content an entry is | type, schema, model |
| entry | エントリー ⚑ | One piece of content | post, item, page, document |
| short name ⚑ | 短い名前 ⚑ | The part of an address that names an entry or a tenant | slug, ID, key |
| revision | リビジョン | One saved state of an entry. It never changes | version, draft |
| save | 保存する | Store a new revision. Nothing public changes | update, submit |
| mark ready | 次回の公開に含める | Decide which revision the next publication contains. Nothing public changes | approve, stage |
| withdraw | 次回の公開から外す | Decide that the next publication does not contain the entry. Nothing public changes | delete, unpublish, remove |
| publish | 公開する | Build a release from what is marked ready and make it what the public sees | go live, deploy, release (as a verb) |
| publication | 公開処理 | One act of publishing, from the request to its outcome | job, task, build |
| give up | 中止する | End a publication that is stuck. Nothing public changes | cancel, abort, delete |
| release | リリース | One published state of a site, kept for good | version, snapshot, build |
| make an earlier release public again | 以前のリリースをもう一度公開する | Make an earlier release what the public sees. No entry changes | roll back, restore, undo, serve |
| public now | 公開中 | What a visitor gets at this moment | live, online |
| not public | 未公開 | Not in what a visitor gets at this moment | draft, private, hidden |
| history | 公開履歴 | The publications and releases of a site | log |
| activity | 操作履歴 | The record of who changed what | audit, log |
| member | メンバー | A person who belongs to a tenant | user |
| owner, editor, publisher, viewer | オーナー, 編集者, 公開担当者, 閲覧者 | The four roles | admin |
| sign in, sign out | ログイン, ログアウト | | log on, sign on |

⚑ *tenant* is a word of those who build such systems; a member thinks of
their organisation, and テナント is first of all somebody who rents a
shop. *エントリー* is also an application for a contest or a job. *Slug*
is jargon in both languages; "short name" is a first proposal. The rule
stands whatever the words become: one name for one thing.

"Draft" is not a word of the studio: a revision that is not public is
*not public*, and a revision that is not marked ready is *not marked
ready*. Those are two different things, and one word for both would be
misread. 非公開 is not used for "not public": it reads as a setting that
somebody chose.

**Addresses.** Pages live beside the interface for programs, which keeps
its addresses under `/v0`. A page names its tenant by the tenant's short
name, and an entry by its kind and its short name, as the public
addresses do. A short name is looked up first and never decides access:
membership does, as today.

**Forms.** One column. A field has its name above it, and under the name
what it is for and what it may contain — also its longest length, in the
unit in which it is counted — before anything is typed. That a field must
be filled in is said in words. The hint and the error of a field are
tied to it for a screen reader (`aria-describedby`), and a field for
something about the person says so to the browser. The browser's own
checking of a form is switched off (`novalidate`): its messages are in
the language of the browser, not in the one that the person chose, and
the server checks everything anyway. A form that fails shows what was
typed, a summary of the problems at the top that leads to each field,
and the problem at the field, in words. **A field that holds a secret is
the exception: it comes back empty, and the page says so.** The field
for the key accepts pasting and a password manager; nothing in the
sign-in has to be remembered, copied by hand or worked out (WCAG 3.3.8).

A save that is based on an old revision does not overwrite: the page
shows that somebody else saved, and both texts.

**Nothing typed is lost** — with one stated exception.

| What happens | What the person gets |
|---|---|
| The form has an error | The form again, with everything that was typed |
| Somebody else saved in the meantime | Both texts, and nothing overwritten |
| The request did not arrive | The browser shows its own page for that. Sending the form again from there does the act once |
| The form was sent twice | The outcome of the first time, said as that: nothing is done twice, and nothing is refused as "taken" or "changed by somebody else" because of the first sending |
| **The session ended while they wrote**, or they have signed in again in another tab | See below |
| **The cookies of the browser were removed while they wrote** | The exception. The studio cannot tell this form from one that somebody else made, and does not accept it. The page says that nothing was saved |

When a form arrives and nobody is signed in — or somebody else is than
the one the form was made for — the studio does not carry it out. If the
form is genuine (it has the exact origin and a valid token, below), the
answer is the sign-in page with what was sent inside it, and it says:
*You are signed out. Your text is not saved. It is kept only in this
page: sign in here, and do not close it.* After signing in, the person
gets the form again with what they typed, marked as not saved yet. They
read it and save.

- Nothing is saved on the way: who saves must be somebody who has just
  signed in and has seen what they save.
- The text goes back to the form only for the principal that it was
  written by. If somebody else signs in, it is dropped, and the page
  says so.
- Where the person is sent after signing in is a path of the studio, and
  nothing else is accepted.
- The controls for language and for signing out, on a page with a form,
  send the form along, so that using them does not empty it.
- The first line break of a text is kept: HTML drops a line break that
  directly follows the opening of a text field, so the page writes one
  more.

A browser sends the line breaks of a form as a carriage return and a line
feed, whatever the person typed. The stored text has line feeds only, and
the core refuses a carriage return and repairs nothing. The code that
reads a form therefore undoes what the form did — that pair becomes a
line feed, and nothing else is changed — before the text is validated.
This is the decoding of a form, in one place and with its own tests, not a
repair of what somebody wrote: a carriage return that stands alone is
still refused, with its message.

### How it works

**Which address takes which proof.** The studio has two interfaces, and
each takes one kind of proof of who asks, and never the other's:

| Addresses | Proof | Changes by |
|---|---|---|
| The pages | The cookie of a session | `POST` only. A `GET` never changes anything |
| The interface for programs, under `/v0` | The key of development in a header, as today | Its own methods, as today |

**The interface for programs never reads a cookie.** A browser cannot be
made to act there by another page, because nothing that a browser sends
by itself is a proof there.

**Sessions.**

- Signing in makes a secret of 256 random bits, from the platform's
  source for secrets. The browser gets it in a cookie; the registry
  stores only its SHA-256 digest, with the principal, the time of
  signing in, the time of the last request, and the time of ending.
- The cookie cannot be read by scripts, is sent only over HTTPS, and
  belongs to the studio's exact hostname, so that no other hostname
  under the same domain can set or replace it: `__Host-` prefix,
  `Secure`, `HttpOnly`, `SameSite=Lax`, `Path=/`. `SameSite` is kept as
  one more obstacle. **Nothing relies on it**: the sites of tenants will
  be the same "site" as the studio.
- A session ends when the member signs out, 24 hours after signing in, or
  after a time without a request — whichever comes first. That time is 60
  minutes, and **the person can choose 10 hours instead when they sign
  in**. The choice is always offered and asks for no reason; the page
  says that the longer time is meant for a computer of one's own. Ending
  is a fact in the registry, not the absence of a cookie.
- **"Without a request" means**: since the last page was loaded or the
  last form was sent. Typing does not count, because nothing tells the
  studio about it. Every page says so in those words, beside the way to
  sign out: *You are signed out 60 minutes after you last loaded a page
  or sent a form. Typing alone does not count.*
- **Why these numbers.** The standard does not allow a limit of time that
  a person cannot turn off, adjust or extend (WCAG 2.2.1), unless it is
  longer than 20 hours. A warning shortly before the end, with a way to
  extend, needs a script, and the pages have none. So the short limit can
  be adjusted before it is met to ten times its length, which is what
  the standard asks, and the long limit is longer than 20 hours. A test
  holds the three constants to those two conditions. And what a person
  typed survives the end of a session (above), so that the limit costs
  time and not work.
- A session names a principal and nothing else. It holds no tenant, no
  role and no permission: those are read for every request, as today, so
  a change of a role takes effect with the next request.
- Signing in replaces whatever session the browser had; a session is
  never taken over from before the sign-in.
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

**Forged requests.** A `POST` to a page is carried out only if it passes
both of the following. Each would be enough alone in a browser that
works as specified; they fail in different ways, so both are required.

1. **The exact origin.** The request has an `Origin` header, and it is
   equal — scheme, host and port — to the origin of the address that the
   request arrived at, which is one of the studio's own hostnames. A
   request without the header, or with `null`, is refused. If the
   browser also says where the request came from (`Sec-Fetch-Site`), it
   must say `same-origin`: `same-site` is refused, because that is what
   a tenant's site under the same domain would be. So that the browser
   sends the origin with the studio's own forms, every page answers with
   `Referrer-Policy: same-origin`.
2. **The token of the form.** Every browser that is shown a page gets a
   second cookie with a secret of its own, 256 random bits, under the
   same rules as the cookie of a session. Every form carries a token:
   the keyed digest (HMAC with SHA-256) of a fixed label and of the
   principal that the form was made for — or of "nobody" — under that
   secret. The studio computes it again and compares in constant time.
   - Nobody who cannot read that cookie can make a token, and no other
     hostname can set the cookie.
   - The token does not come from the session, so the forms that have no
     session have one too — the sign-in, the choice of language — and a
     form stays genuine when the person signs in again.
   - It is bound to the principal, so that a form made for one person is
     not carried out for another who uses the same browser afterwards.
   - Signing out replaces the secret: every form that was open then is
     dead.

What happens to a `POST`:

| The origin | The token | Signed in as the one the form was made for | The studio |
|---|---|---|---|
| Not exact | — | — | Refuses. Nothing of the request is looked at, kept or given back |
| Exact | Not valid | — | Refuses, the same way |
| Exact | Valid | No: nobody, or somebody else | Carries nothing out. Gives the text back through the sign-in page (above) |
| Exact | Valid | Yes | Looks at the request |

**An act is done once.** Every form that changes something carries a key
that was made with the page, random and used for nothing else. The key
is stored in the event of the change, in the same transaction, and the
tenant data and the registry each refuse the same key twice. A form that
arrives with a key that was used shows the outcome of that first time
and does nothing. For a publication the key is the one that the
foundation already asks for.

**The record of changes.**

- Every change of a database writes one event, **in the same transaction
  as the change**: when, who, in which tenant, what kind of act, on
  what, the key of the form, and the few values that identify it. A
  change cannot happen without its event, and an event cannot exist
  without its change. Events therefore live where their changes live:
  changes of members in the registry, changes of content and publication
  in the tenant data. The activity page reads both.
- **A publication is several changes, and one of them is in no
  transaction.** Each step that a publication records in the tenant data
  writes its event with it: requested, published, failed, given up. The
  moment at which the public sees a new release is the write of the
  site's pointer in the store of releases, and no transaction of a
  database contains that. Between that write and the step that records
  it, a release can be public whose event "published" does not exist
  yet. The foundation closes that gap by repeating the request, and the
  page of a publication that is not finished offers exactly that.
- An event names things by their identifiers, never by a name or a
  title: a name can change, and a record must not. No content of an
  entry, and no secret, is ever in an event.
- Who acted is a principal, or the operator. The operator need not be a
  principal, and the record says "the operator" then.
- Signing in and signing out are recorded in the registry. They belong
  to no tenant, and no page of this milestone shows them.
- **What is not recorded here**: a request that was refused, and a
  request that failed without changing anything. They are in the log,
  with the identifier of the request. The requirement that asks for them
  in the record (F-AUD-1) stays met in part, and says so.
- Events are only ever added. The catalogue has no statement that changes
  or removes one, and a test says so.

**Reasons are values.** Today a use case that refuses says why in an
English sentence, and the reason of a failed publication is stored as
one. For a page, every such reason becomes a value — an identifier and
its parameters — and the sentence is a message of the catalogue in each
language. The interface for programs renders the same values in English,
as before. A reason that was stored before this change is shown as "the
reason was recorded in an older form", with the stored text marked as
such.

**Pages.**

- HTML is made on the server, by code in a new crate that depends on the
  core and on nothing of the platform, so every page is tested natively.
  How it is made is decided in
  [decision record 0019](../../docs/src/adr/0019-how-html-is-made.md).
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
  it never removes the outline of the focus; and it does not break when
  a person sets their own spacing of lines, letters and words.
- **A page is small.** The HTML of a page without the text of a tenant,
  and the stylesheet, together stay within 64 KiB before compression — a
  working number, to be set again when the first pages exist. The gate
  measures every page. The text of a tenant comes on top: an entry of
  the longest length, in Japanese, is about 180 KB by itself.
- **Every answer that is a page has these headers**, and a test reads
  each:

| Header | Value | Keeps out |
|---|---|---|
| `Content-Security-Policy` | `default-src 'none'; style-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'` | A script, anything from elsewhere, a form that posts elsewhere, being shown inside another page. `frame-ancestors` is written out: it does not follow from `default-src` |
| `X-Frame-Options` | `DENY` | The same, for a browser that does not know the line above |
| `Cache-Control` | `no-store` | The pages of the member before, on a shared computer; a copy at something in between |
| `X-Content-Type-Options` | `nosniff` | An answer read as another kind of content |
| `Referrer-Policy` | `same-origin` | An address of the studio told to another site; and it is what makes the browser send the origin with the studio's own forms |
| `Cross-Origin-Opener-Policy`, `Cross-Origin-Resource-Policy` | `same-origin` | Another site holding a handle on a page of the studio, or loading from it |

  The stylesheet is the one answer that may be kept: its address changes
  when it does.

**Languages.**

- Every text that a person reads is a message with an identifier, in one
  file for each language. A test fails when the languages do not have the
  same messages with the same parameters.
- The language is the person's explicit choice if they made one, otherwise
  what the browser asks for, otherwise English. The choice is on every
  page, each language under its own name: *English*, *日本語*. It is kept
  in a cookie of its own, under the same rules as the others, which holds
  nothing but the choice, so that it also holds on the sign-in page.
  Choosing is a form like every other. Every page states its language.
- **Times.** A time is shown in the form of the language — the month as
  a word in English, year, month and day in Japanese — and always says
  what it is measured in. That is UTC until the person chooses a fixed
  distance from UTC, such as `UTC+09:00`, which is kept like the
  language and shown with every time. It is a distance and not a place:
  the studio does not know about daylight saving time, and says so where
  the choice is made. Without a script the studio cannot know the zone
  of a browser, and it does not guess from where a request comes.
- A message with a number in it has a form for each case of the language.
- **Text of a tenant inside a page** — a title, a name, a body — is not
  text of the studio. It is marked as being of unknown language until
  content carries its language, so that a screen reader does not read
  Japanese with an English voice by instruction; it sets its own
  direction from its first strong character; and it is isolated, so that
  it cannot change the order of the text around it. Identifiers are
  marked as not to be translated. **This is a stated shortfall**: the
  standard asks that the language of each part can be determined (WCAG
  3.1.2), and "unknown" does not meet it. It is met when content states
  its language, which is part of *Content model and workflow*; until
  then the record of conformance names it.

**Every request gets an identifier**, which appears in the log and on an
error page, so that a report can be matched to what happened.

### Security

New flows of data, and what answers each:

| New | Risk | Answer |
|---|---|---|
| A cookie that the browser sends by itself | Another site makes the browser act for the member — also a tenant's site under the same domain | The exact origin and the token, both |
| The same | A tenant's site shows a page of the studio inside its own, and has the member press a button without knowing | No page can be shown inside another page |
| A secret in a cookie | It is stolen from the database, or read by a script, or set by a neighbour | Only its digest is stored; scripts cannot read the cookie; there are no scripts; the cookie belongs to the exact hostname |
| A form before anybody is signed in | Another site signs the person in as somebody else, or changes their language | Those forms have a token too, from the secret of the browser |
| HTML that contains what tenants wrote | A tenant's text runs in a member's or an operator's browser | Typed text, always escaped; a policy that allows no script |
| Sessions that outlive their reason | A member whose role was taken away keeps acting | Roles are read for each request; sessions end on the server |
| A sign-in form | Guessing the key; the key shown in a page | The key has at least 32 characters; the form exists in development only; a secret field is never given back. Limits on the rate come with real sign-in |
| A page for each address | A page reveals that something exists | For somebody who is not a member, "not yours" and "does not exist" stay one answer, also as pages |
| Pages kept by the browser | The next person at the computer goes back and reads | No page is stored |
| Text of one member shown to another, in a page | Characters that cannot be seen, or that change the direction of text, make a name or a title read as something else | Isolation of every text of a tenant, above. For a text that names something to another person, open question 6 |
| What was typed, given back through the sign-in page | Somebody prepares a text for a member to save | Only a form with the exact origin and a valid token is given back. It comes back marked as not saved, and only to the principal who wrote it |
| An address to go to after signing in | The person is sent to another site | Only a path of the studio is accepted |
| A cookie for the language and for times | It is set by another site | It belongs to the exact hostname, holds one of a fixed list of values, and a value that is not on the list is ignored |
| A session that lasts 24 hours, or 10 hours without a request | A computer left open | The long limit is the person's choice, said to be for a computer of their own. Signing out ends the session in the registry and kills every open form |
| An identifier of a principal passed along by a handler | A handler acts for somebody who did not sign in | The signed-in principal as a proof, above |
| An outcome named in an address | A link makes a page say "Published" | An outcome is shown from the record, to the person who caused it |

**Not answered here**, and said so: the studio and the sites of tenants
under one domain remain neighbours to a browser. Everything above holds
against that. Whether the studio should live under another domain
altogether is decided in *Hostnames and delivery*.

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
- **A token of the session in every form.** It is what this RFC first
  said. The sign-in form has no session; and a member who signs in again
  in another tab has a new session, so that the form in the first tab
  would be refused as forged and its text lost.
- **Relying on the browser not to send the cookie from another site**
  (`SameSite`). The sites of tenants and the studio will be one "site"
  to a browser.
- **Numbered or named zones of time**, with daylight saving time. They
  need data about zones that the core does not have, and that changes
  several times a year.
- **The pages inside `teigdeig-api`.** They would mix two interfaces whose
  rules differ: one answers programs with problem documents, the other
  people with pages.

## Acceptance criteria

1. The journey — sign in, choose a tenant, write an entry, mark it ready,
   publish, see the history, make the earlier release public again, sign
   out — can be completed in both languages: with a keyboard alone; with
   a screen reader; enlarged to 400 %; at a width of 320 CSS pixels; with
   colours that the system forces; with spacing of text that the person
   sets; by speech. *Shown by* the end-to-end gate for the requests, and
   by the recorded pass by hand of criterion 15.
2. A session has each property of the design. *Shown by* a test for each
   that fails without it: the flags of the cookie; the digest in the
   registry; both ways of expiring; the longer limit when it was chosen;
   that the longer limit is at least ten times the shorter and the
   longest life more than 20 hours; ending by signing out; a new session
   at every sign-in; a changed role taking effect on the next request.
3. **On every changing address of the pages**, each of the following is
   refused without changing anything, and without giving anything back:
   no token; a token made for another principal's secret; no `Origin`;
   `Origin: null`; the origin of another site; the origin of another
   hostname under the same domain; another port; another scheme;
   `Sec-Fetch-Site: same-site` or `cross-site` with an origin that is
   otherwise right. And the interface for programs ignores the cookie of
   a session on every one of its addresses. *Shown by* a test that walks
   all addresses with all cases, and that fails when an address is added
   without it.
4. Every change of a database writes exactly one event, in the same
   transaction, and no statement changes or removes an event. A
   publication writes one event for each step that it records. *Shown
   by* a test over every changing operation, and by the tests of the
   catalogue.
5. A value that a tenant wrote is escaped on every page that shows it.
   *Shown by* a test that puts markup into every field and looks at every
   page.
6. Every page, in every state that it can be in and in both languages,
   passes the checks of structure; every pair of colours that the
   stylesheet uses passes the check of contrast; every page is within its
   size. *Shown by* native tests and by the gate.
7. Every answer that is a page has each header of the design with its
   value, and no page loads anything from elsewhere. *Shown by* the gate,
   header by header.
8. Both languages have the same messages; no text of a page comes from
   outside the catalogue; no use case hands a sentence to a page. *Shown
   by* a test, and by the types.
9. The isolation tests hold for pages as they do for the interface for
   programs: with two tenants, on every page.
10. A page cannot be misread in the ways that the design names: a cut
    list; each way in which a publication can end; a release that is
    made public again; an entry that was withdrawn. Every outcome of
    every act is in the title and is the first thing under the heading,
    and no two outcomes share a sentence. An address that names a record
    that is not the person's own shows no outcome. *Shown by* a native
    test of each page in each of those states.
11. A text of several lines that is typed into a form is stored with line
    feeds only, a text that begins with a line break keeps it, and a
    carriage return that stands alone is refused. *Shown by* a test of
    the form's decoding and by the journey.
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
    colours; spacing of text; speech. The record names what does not
    conform, beginning with the language of a tenant's text. *This
    criterion cannot be met by the development team alone* (D-18).
16. Text that was typed is given back in each case of the table *Nothing
    typed is lost*, and is saved by none of them without the person; in
    the one stated exception nothing is saved and the page says so; a
    secret field is never given back; text is not given back to another
    principal. *Shown by* a test of each.
17. Every term of the table of words is used for its meaning and for no
    other, in both languages, and the Japanese has been read by somebody
    whose language it is. *Shown by* a test over the catalogue for the
    words that must not be used, and by the reader's record.
18. Text of a tenant is isolated on every page that shows it: a title
    written from right to left, and a name with characters that change
    the direction, leave the text around them as it was. *Shown by* a
    native test with such texts in every field.
19. **Every form that changes something does its act once.** Sent twice
    with the same key — one after the other, and at the same time — it
    changes once, and the second answer is the outcome of the first.
    *Shown by* a test over every changing form.
20. **A publication changes what the page showed, or nothing.** When
    what is public, or what is marked ready, changes between the page
    and the request, nothing is published and the page shows what would
    change now. *Shown by* a test of each of the two.
21. No page can be shown inside another page, and no page is stored by
    the browser. *Shown by* the headers, in the gate.

## Units

| Unit | Delivers | Depends on |
|---|---|---|
| 002-01 | The shell of a page, with no form: its shape, typed text, the isolation of a tenant's text, the stylesheet, the headers, the catalogue in two languages with the table of words, the language that the browser asks for, the notice of the environment, the error pages, the identifier of a request; the checks of structure, of contrast, of size and of headers in the gate; the protocol for the pass by hand | Decision record 0019 |
| 002-02 | Forms and their protection: the port for secrets; the secret of a browser and the token; the check of the exact origin; the decoding of a form; the key of a form. Its first forms need no session: the choice of language and of how times are shown | 002-01 |
| 002-03 | Sessions: the sign-in page, the cookie, the session in the registry with its limits, signing out; the proof of signing in, taken by the use cases that act for a principal; the page *Your tenants* | 002-02 |
| 002-04 | Changing, recorded: the event in the transaction of its change, with the key of the form; reasons as values, in the use cases and in what is stored; the permission `activity.read` | 002-03 |
| 002-05 | Pages that read, with the use cases that they need: a tenant, entries, an entry by its short name, revisions, history, a publication | 002-03 |
| 002-06 | Pages that write: a new entry, saving, marking ready and withdrawing; text given back after a session has ended | 002-04, 002-05 |
| 002-07 | Publishing: what would change; publishing on condition of what was shown; every outcome; making a release public again; finishing and giving up | 002-06 |
| 002-08 | Members, with their names, and activity | 002-04, 002-05 |
| 002-09 | The pass by hand, by a person, and its record; what it found, corrected; the pages of the book; the threat model | All |

The pass by hand is the last unit and should not be the first time that
a person sees a page: the person of D-18 is asked to look at the shell
of unit 002-01 as soon as it exists, and at the table of words before
any sentence is written with it.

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

1. **How HTML is made.** *Decided:*
   [decision record 0019](../../docs/src/adr/0019-how-html-is-made.md).
2. **The cookies in development.** Whether browsers accept a `Secure`
   cookie with the `__Host-` prefix from `http://studio.localhost` has to
   be tried. If not, the local runtime needs HTTPS, or the development
   environment a stated exception. *Tried in unit 002-02; the architect
   decides.*
3. **How structure is checked.** The pages are made by typed code, so
   most of their structure can be tested natively on what the code
   builds, before any HTML exists. A checker of the finished HTML written
   with the standard library keeps the tools free of dependencies and
   sees less than a browser's engine would; an engine in the gate sees
   more and is a large dependency. Neither sees what a person does. *The
   architect decides with unit 002-01.*
4. **The lifetimes of a session** — 24 hours; 60 minutes, or 10 hours by
   choice — follow from the standard and from having no script, not from
   evidence about use. They weigh the person who needs time against the
   computer that is left open. They are constants in one place, and they
   are decided again with real sign-in.
5. **Short names in addresses.** Kinder to read, and a bookmark breaks
   when a short name changes. They cannot change yet.
6. **Characters that cannot be seen.** The rule for stored text refuses
   control characters and odd line breaks. It accepts characters that
   change the direction of text and characters without width, which
   legitimate text in several languages needs and which can also make one
   name look like another. *The architect's proposal:* isolate every
   text of a tenant wherever it is shown, so that it cannot change what
   stands around it, and refuse nothing in the body of an entry. In a
   text that names something to another person — the display name of a
   member — refuse the characters that override or embed a direction,
   and the ones without width that no script needs to join or to part
   letters. Japanese needs none of them; Persian and the scripts of
   India need two, which stay allowed. *To be settled with unit 002-01.*
7. **Publishing an empty site.** The foundation allows it, because it is
   how a site is emptied. Whether the page asks a second time before it
   does is a question of the design of that page. *Decided with unit
   002-07.*
8. **Who makes the pass by hand, and who reads the Japanese** (D-18).
   Criteria 15 and 17 cannot be met without them, and the table of words
   is not used before its reader has seen it. *The owner names them.
   Units 002-01 to 002-08 can be built before; the milestone cannot be
   finished.*
9. **What was typed, given back through the sign-in page.** The largest
   form of this milestone is an entry of 60,000 characters, about 720 KB
   as a form at the most, which is within the 1 MiB that the studio
   reads. Whether a browser gives so much back reliably has to be tried.
   *Tried in unit 002-06.*
10. **What a browser does when a request did not arrive**, on a page
    that is not stored: whether going back still has the text. The
    design promises only what is certain — that sending again does the
    act once. *Tried in unit 002-06, and the table is made more exact
    with what is found.*
11. **Times.** A fixed distance from UTC is right for Japan all year and
    for many places only half of it. Zones with daylight saving time
    need data that the core does not have. *A decision record, when a
    member needs it.*
12. **The words for a member.** Whether a member should read "tenant" at
    all, and what an entry and a short name are called in Japanese
    (the marked rows of the table). *Asked of the reader of D-18 first.*
13. **Old browsers.** A browser that sends no `Origin` with a form is
    refused. All browsers in support send it. *The protocol of the pass
    by hand names the oldest that were tried.*

## Evidence

*Not implemented yet.*
