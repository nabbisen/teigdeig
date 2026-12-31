# The interface for people

What an interface of teigdeig owes the people who use it: that it can be
used by all of them, and that none of them can misread it. This page
explains the requirements of three groups on [the quality
page](quality.md) — *being understood*, *accessibility* and *languages* —
and says how each is shown to hold. [The people](../product/people.md)
says for whom.

Two things are decided by the owner, on 2026-12-31: the studio is
verified against **WCAG 2.2 at level AA**
([D-13](open-decisions.md#decided)), and it speaks **English and
Japanese** from its first page ([D-02](open-decisions.md#decided)). The
owner added that accessibility and the experience of use need more
thought than a level and two languages. This page is that thought, as far
as it has come. What goes beyond the two decisions is a working
assumption of the architect, and is open to the owner's review like any
other.

No page for people exists yet. The first are designed in RFC 002, in
`rfcs/`.

## Being understood

The owner's brief for the project: interfaces that people are not
confused by and do not misunderstand. An interface is misread when a
person believes something about the system that is not so — that a draft
is public, that a publication worked, that this is their own tenant —
and acts on it. Each rule below closes one way of being misread.

| # | Rule | What it prevents | How it is checked |
|---|---|---|---|
| Q-UND-1 | **One name for one thing**, in each language, everywhere: page, message, documentation, interface for programs | "Publish" here and "go live" there, read as two acts | The table of terms; every text comes from the catalogue; review by a reader of the language |
| Q-UND-2 | **A page says where the person is**: the environment, the tenant, who is signed in — and, where content is concerned, what the public sees now | Work in the wrong tenant; a test system taken for the real one | A native test of every page |
| Q-UND-3 | **A control says in words what it does.** Acts that differ in effect differ in name and in look. No control is a picture alone | Publishing when saving was meant | A native test: every control has a visible text from the catalogue; no two acts share one |
| Q-UND-4 | **Before an act that the public will see, or that cannot be taken back, the page says exactly what will change and for whom.** Acts of every day are not asked about twice | A site emptied by a publication that was meant to add one entry; and the habit of confirming without reading | A native test of each such page, in each state |
| Q-UND-5 | **After an act, its outcome is the first thing on the page, and in the page's title.** A failure never looks like a success. When nothing changed, the page says that nothing changed | "It probably worked" | A native test of each outcome of each act |
| Q-UND-6 | **What a person typed is kept wherever it can be, and where it cannot be, the person is told**: it is kept through an error, a conflict with somebody else's change, a time limit, and a request that failed or was sent twice. Where it cannot be kept, the page says so — beforehand where that is possible: without a script nothing can warn somebody who leaves a page, so every page with a form says that leaving it discards what is not saved; and a form that cannot be accepted is answered with the sentence that nothing was saved. Both lists are written out, case by case, in the RFC of the pages | Work written twice; work not written again; work believed saved that is not | A test of each case of both lists |
| Q-UND-7 | **An error says what happened, whether anything changed, and what can be done.** It blames nobody, and it carries the identifier of the request | A person who tries again and does it twice, or gives up when once more would do | A native test: every refusal of the interface for programs has a message for people, in every language |
| Q-UND-8 | **Nothing hurries a person.** Nothing moves, blinks or changes by itself. A limit of time that security needs is said beforehand, can be made longer, and costs no work | An act made in haste | The pages have no script; the tests of the session |
| Q-UND-9 | **A list says whether it is complete. A page with nothing on it says what comes first** | "There is nothing else" | A native test of each list, cut and empty |
| Q-UND-10 | **The same thing is in the same place, in the same order, under the same words, on every page** | Searching; pressing what stood there on the page before | A native test over all pages |
| Q-UND-11 | **The interface is honest.** No choice is made for a person in the platform's favour; declining is as easy as agreeing; the dangerous choice is never the one that is prepared | Consent that was not given | Review of every page that asks for a choice |
| Q-UND-12 | **Every page works without a script and is small**: its HTML and its stylesheet together stay within a stated size | A page that does not come, on a slow or broken connection | The gate measures every page |
| Q-UND-13 | **The interface for programs keeps the same rules in its own form**: one name for one thing, a refusal that says what to change, a time with its zone, a list that says whether it is complete, a version that says whether it is promised | A site that shows the wrong thing because its builder guessed | The reference, and the tests behind it |

**Why confirmation is rare.** A question that is asked every time is
answered without being read. So the rule is not "ask before anything
important". It is: make the ordinary act safe — saving never publishes,
publishing can be taken back — and ask only where the public would see
something that the person may not have meant, with the particulars on the
page: *this publication removes 14 entries from the site of Dovre Bakery
and adds none*.

## Accessibility

### The standard

The studio conforms to **WCAG 2.2, level AA**: every success criterion of
levels A and AA, on every page, for every complete process — a journey
that is accessible except for one step is not accessible. WCAG 2.2 is a
recommendation of the W3C of 5 October 2023 and the international
standard ISO/IEC 40500:2025. A page that conforms to it also conforms to
WCAG 2.1 and 2.0, which most laws and national standards still name.
Which laws apply to teigdeig is not decided
([D-12](open-decisions.md)), and no claim about any of them is made.

**Conformance is something that is shown, not something that is said.**

### What the criteria ask of the design

Most criteria are met by building pages plainly. These are the ones that
decided something:

| Criterion | What it decides |
|---|---|
| 1.3.1 Info and Relationships; 4.1.2 Name, Role, Value | Pages are made of the elements that HTML has for the purpose — headings, lists, tables with headers, labelled fields, buttons — so that the structure a person sees is the structure a program reads. No element is made to act as another |
| 1.4.1 Use of Color; 1.4.3 and 1.4.11 Contrast | A state is said in words, never by colour alone. Every pair of colours that the stylesheet uses is checked by a gate: 4.5 to 1 for text, 3 to 1 for the outline of a control and of the focus |
| 1.4.4 Resize Text; 1.4.10 Reflow; 1.4.12 Text Spacing | One column that reflows; no width, height or size of text fixed in pixels; a page works at 320 CSS pixels and at 400 % |
| 1.3.5 Identify Input Purpose | A field for something about the person says so to the browser, so that it can fill it in |
| 2.1.1 Keyboard; 2.4.3 Focus Order; 2.4.7 Focus Visible; 2.4.11 Focus Not Obscured | Everything is a link, a button or a field, in the order of reading. The focus is always drawn and never restyled away. Nothing stays fixed over the page, so nothing can cover the focus |
| 2.2.1 Timing Adjustable | **A session that ends after a fixed time does not conform.** The person can make the limit longer before it is reached, and the longest life of a session is more than twenty hours; see RFC 002 |
| 2.4.1 Bypass Blocks; 2.4.2 Page Titled; 2.4.5 Multiple Ways; 2.4.6 Headings and Labels | A link to the content comes first; a title that names the page, the tenant and the outcome; every page of a tenant can be reached from its navigation and from the tenant's own page |
| 2.5.7 Dragging Movements; 2.5.8 Target Size | Nothing is dragged. A target is at least 24 by 24 CSS pixels; the studio makes its main ones 44 |
| 3.1.1 and 3.1.2 Language of Page and of Parts | The page states its language. Content of a tenant inside the page states its own — **which it cannot do yet**: content does not carry its language before *Content model and workflow*. Until then a tenant's text is marked as of unknown language, and that is a stated shortfall against 3.1.2 |
| 3.2.3, 3.2.4, 3.2.6 Consistent Navigation, Identification, Help | Rule Q-UND-10 |
| 3.3.1 to 3.3.4 Errors | Rules Q-UND-4, Q-UND-6 and Q-UND-7; a form that fails names each problem at its field and at the top |
| 3.3.7 Redundant Entry | Nothing is asked for twice in one process |
| 3.3.8 Accessible Authentication | Signing in asks for nothing that has to be remembered, worked out or copied by eye. It decides the design of real sign-in ([D-04](open-decisions.md)) |
| 4.1.3 Status Messages | Without scripts a page does not change after it is shown, so an outcome is never a message that appears: it is the page (Q-UND-5) |

### Beyond level AA

Some criteria of level AAA, and some advice for people with cognitive
disabilities, cost little in an interface that is made on the server and
has no script. They are adopted where they do: text at a contrast of 7 to
1; a focus indicator of the stronger kind (2.4.13); targets of 44 pixels
for the main acts; no change that the person did not ask for (3.2.5);
help on the page where it is needed (3.3.5); plain words, with every
term of the product explained where it first appears. This is a working
assumption, and no claim of level AAA is made.

### An authoring tool

A content management system is an authoring tool, and the W3C has a
standard for those: ATAG 2.0. It has two parts, and the second is the
one that a level for the studio's own pages does not cover.

| Part | Asks | In teigdeig |
|---|---|---|
| **A**: the tool itself is accessible | That an author with a disability can do everything | The studio conforms to WCAG 2.2 AA. Also: what an author edits can be read as text; a preview is as accessible as the page it shows |
| **B**: the tool helps authors produce accessible content | That what comes out can be accessible, and that the tool leads there | The four duties below |

1. **teigdeig never makes inaccessible output by itself.** What it
   generates — an index, a page if it makes pages — conforms as it is.
2. **Nothing that accessibility needs is lost on the way.** What a member
   enters — the language of a text, the text of an image, a structure —
   reaches the public contract whole (Q-ACC-8).
3. **The accessible way is the way that is offered.** An image is added
   together with its text. Structure is entered as structure — a
   heading, a list — and not as markup or as styling. The language of an
   entry is a field, with the site's language prepared.
4. **A member is told before publication what a visitor would miss**: an
   image without a text, a heading that skips a level, a link whose words
   say nothing. Telling is not refusing: the member decides, and the page
   says what was decided.

ATAG 2.0 is the frame for these, not a claim: conformance to it is not
planned to be declared. A charter to revise it was proposed at the W3C in November 2026; no revision exists. Most of this
belongs to the milestones *Content model and workflow* and *Media*; it is
written now because the content model has to have the places for it.

### What visitors get

A visitor's page is made from what teigdeig publishes ([the
people](../product/people.md#what-is-owed-to-visitors-by-whom)).

- **Today** the public contract is JSON, and its documents do not say
  which language they are in. A site that is built from them cannot
  state the language of its pages from the content alone. This is a gap
  of 0.1.0, to be closed with the content model (Q-ACC-8).
- **If the platform makes pages** ([D-01](open-decisions.md)), each of
  them conforms to WCAG 2.2 AA, and no configuration that a tenant can
  choose makes one that does not: a colour is checked against its
  background when it is chosen, not after a visitor has failed to read it
  (Q-ACC-5, Q-ACC-9).
- **The public side records nothing about a visitor**, sets no cookie,
  and needs no script.

### How conformance is shown

No single kind of check can show it, so there are five, each for what it
can see:

| Evidence | Sees | When |
|---|---|---|
| **By construction** | That a field cannot be built without its label, an image without its text, a page without its title and language: the types refuse | When the code is compiled |
| **Native tests** | The structure of every page, in every state that it can be in, in every language: one main heading and no skipped level, landmarks, labels, the order of reading, the title, the language of the page and of its parts, headers of tables, the words of links, the summary of errors | In the `test` gate |
| **Checks of the gate** | The stylesheet: the contrast of every pair of colours in use, sizes of targets, nothing fixed in pixels, the focus never removed. Every page: its size, and that it loads nothing from elsewhere | In a gate |
| **By hand, by a person** | What no program sees: whether the order makes sense, whether a screen reader says something useful, whether it can be done by keyboard without getting lost, enlarged to 400 %, at 320 pixels, with the system's own colours, by speech, on a telephone — in both languages, with the tools that are usual for each | Before every release that changed a page; recorded with the tools and their versions |
| **By others** | What the builders cannot see in their own work: an independent audit, and people who use assistive technology every day | Before the first real tenant (Q-ACC-6) |

Automated checks find a part of the problems, and it is the smaller part
of what matters to a person. Passing them is necessary and says little.

**A person is needed.** The development team of this project are
language models. They can build to the standard and test structure; they
cannot hear a screen reader. Who makes the pass by hand, and who reads
the Japanese as their own language, is an open decision
([D-18](open-decisions.md)).

**A statement of accessibility** is published from the first deployment
that people can reach: what was tested and how, what is known not to
conform, and how to report a barrier. A barrier that is reported is
handled as a defect.

## Languages

### The languages of the studio

English and Japanese, from the first page: two languages with different
scripts, different order of words and different conventions, so that the
mechanism is tested by the second language and not only prepared for it.

| # | Rule | Why |
|---|---|---|
| Q-LNG-2 | Every text that a person reads is a whole sentence in a catalogue, with named places for values. No sentence is put together from parts in code | The order of words differs between languages; a part that is translated alone is translated wrong |
| Q-LNG-6 | The language is the person's explicit choice, else what the browser asks for, else English. The choice is on every page, each language under its own name — *English*, *日本語* — and never as a flag. Where a person is, is never used | A country is not a language |
| Q-LNG-4 | A date is written so that it cannot be read two ways — the month as a word, or year, month and day in that order — and a time says its zone | 03/04 is two different days |
| Q-LNG-7 | Text of a tenant that is shown inside a page keeps its own language and its own direction, and cannot change how the text around it reads | A title in Arabic inside a Japanese page; and a name made to read as another one by characters that cannot be seen |
| Q-LNG-8 | The words of a language are written by, or reviewed by, somebody who reads it as their own. The terms of the product are fixed in a table for each language before the pages are written | A translation that is correct and that nobody would say |
| Q-LNG-9 | The layout does not know left from right: it knows *start* and *end*. Text may become half as long again without breaking a page | A language written from right to left is then a catalogue and a review, not a redesign ([Q-LNG-5](quality.md#languages) stays open) |

**What Japanese asks for in particular**, as far as it is known to the
architect — to be confirmed by a reader of the language:

- A message with a number in it is written so that it is right for every
  number in each language, or has a form for each case that the language
  has. English has two; Japanese has one.
- The page states `ja` as its language, so that a browser chooses the
  Japanese forms of the characters that Japanese shares with Chinese, and
  a screen reader chooses a Japanese voice.
- The fonts are the ones of the person's system. No font is loaded.
- No space is put between characters to spread a word, and no emphasis is
  made by slanting: the first breaks how a screen reader reads the word,
  the second does not exist in the script.
- Lines break by the rules of the language, which the stylesheet asks
  the browser for.
- Text is entered through an input method that composes it. The pages
  have no script, so nothing can react to a key before the composition is
  finished.
- A person has one name, in one field. Nothing asks for a first and a
  last one.
- Characters of full width and of half width are both accepted where
  text is accepted, and neither is changed. Where only some characters
  are allowed, as in a slug, the message says which.
- The level of politeness is one, throughout: the plain polite form.

### The languages of content

Independent of the studio's (Q-LNG-1): a member who reads the studio in
English can publish in Japanese, and the other way round.

- Text is stored exactly as it was entered, or refused
  ([the rule for text](../design/content.md#the-rule-for-text)). Nothing
  is normalised. Two texts that look alike can therefore be different;
  where that matters — a name that must be unique — the rule that
  compares them says how.
- Every piece of content states its language, and with it its direction
  (Q-ACC-8). *Planned with the content model.*
- A length is counted in characters as the rule for text counts them,
  and a message about a length says so in the same unit.

## For those who build on the public contract

Somebody who builds a tenant's site is a user as well, and the contract
is their interface (Q-UND-13). What the foundation already keeps is in
[the reference](../reference/public-contract.md): strict types, stable
names of refusals, times in UTC, an address that says `v0`. What it owes
them beyond that: every field documented with what an empty value means;
examples that a gate runs; and a guide to building a site that conforms,
from content that carries what is needed.

## What is not known

- Whether any of this is right for the people who will use teigdeig.
  Nobody has watched one of them use anything.
- How the pages behave in the screen readers that are usual in Japan.
- Whether the checks of structure can be written with the tools that the
  project allows itself, or need a browser's engine in the gate (RFC 002).
- Which laws name which standard for the first tenants and their
  visitors ([D-12](open-decisions.md)).
