# 0019 — How HTML is made: a small builder of our own

**Status.** Accepted

Decided by the architect on 2026-12-31, after a trial. RFC 002 left this
open and asked for it before its units begin.

## Context

The studio's pages are made on the server, without scripts
([RFC 002](https://github.com/nabbisen/teigdeig/blob/main/rfcs/accepted/002-the-studios-first-pages.md)).
The design asks four things of the way they are made:

1. **Text is typed.** A page can be given two kinds of text only: a
   message of the catalogue, and a value from data, which is always
   escaped. A plain string cannot become part of a page — and it is the
   compiler that refuses it, not a convention.
2. **By construction**, a field of a form cannot be made without its
   label, and a page not without its title and its language.
3. Text of a tenant is isolated wherever it is shown.
4. No `unsafe`, no panic, few dependencies, a small module, and code
   that a reviewer can read and a developer can write without mistakes.

The first three are what makes "no text of a tenant is ever executed"
and "no text bypasses the catalogue" facts instead of intentions. A way
of making HTML that keeps them only when everybody remembers to is not
enough for this project.

## The trial

Four candidates rendered the same page — an entry being edited, with a
form, its errors, a text of 58,000 characters and hostile text in every
field — from the same data, in both languages, for
`wasm32-unknown-unknown`. For each, the smallest piece of code was
written that puts a plain string into a page, and compiled.

| | A builder of our own | maud 0.28.0 | askama 0.16.1 | leptos 0.8.23, rendering on the server |
|---|---|---|---|---|
| A plain string in a page | **Refused by the compiler**, in each of eleven attempts | Compiles: `html! { p { "Hello" } }` | Compiles: literal text in a template | Compiles |
| Markup that is not escaped | No way to write it from a page | Compiles: `from_already_escaped` | Compiles: `\|safe`, or a template declared as text | Compiles: `inner_html`. And **without any attempt**: the body of a text field is not escaped, and a text became a script |
| A field without its label; a page without title and language | Refused by the compiler | Compiles | Compiles | Compiles |
| A tenant's text that is not isolated | No way to write it | Compiles | Compiles | Compiles |
| Crates from outside, compiled into the module | 0 | 2 | 2 | 121, two with licences outside the list |
| What making HTML adds to the module, compressed | 2.4 KB | 1.8 KB | 3.3 KB | 327 KB |
| Lines for the page; lines of support written for it | 42; 195 | 47; 158 | 65; 128 | 47; 143 |

The sizes are of what the compiler writes, without the later steps of
the build, and "adds" is measured against the same data and messages
put into one string without markup. The pages were compared natively;
the modules were not run. With wrappers of our own, the three libraries
keep the rules for whoever uses the wrappers — and each keeps a way
around them that compiles.

## Decision

1. **HTML is made by a small builder of our own**, in the crate of the
   pages. It depends on nothing outside the workspace.
2. **One module writes markup, and no other can.** The function that
   writes a fixed piece of markup is private to it and takes a text that
   is fixed in the code. A page is written with what that module offers:
   a frame, headings, lists, links, a form and its fields.
3. **A page gets text in two kinds only**: a message of the catalogue,
   and a value from data. Among elements, a value from data is always
   written escaped and isolated by its own element. Where no element can
   stand — in the title of a page, in an attribute — it is escaped and
   isolated by the two characters that Unicode has for it (U+2068 and
   U+2069), after the characters that embed, override or isolate a
   direction (U+202A to U+202E, U+2066 to U+2069) are left out of that
   copy: an element ends what they begin, and here nothing would.
4. **A value from data is made from a value of the domain**, not from a
   string: from a title, a name, a short name, a body, a number, a time.
   The conversions are in one module, and the check of the `policy` gate
   that says where a proof of access may be made is extended to say
   where a value for a page may be made.
5. **What cannot be built cannot be wrong**: a field takes its label,
   its hint and its possible error when it is made; a control exists
   only inside a form, and a form has one button, its own; a form takes
   its address from a list of the studio's own, and writes its hidden
   values — its token, its key, what it was shown — itself: a page
   cannot add one. One form can carry another, whole and unchanged: the
   sign-in page, when it gives a form back; a frame takes its title, its language and its one
   main heading.
6. **The details of HTML that bite are the builder's, with a test
   each**: the escaping of text and of attributes; the body of a text
   field, which is escaped like any text and keeps a leading line break;
   an address, whose parts are encoded.
7. **The builder is tested as what it is**: that every page it can make
   is well formed, and — as the trial did — that each way around it does
   not compile. Those examples that must not compile are kept in the
   crate.

## Alternatives

- **maud.** The smallest, and pleasant to read. Its macro takes any text
  and offers a way to write markup that is not escaped. The rules would
  hold by review.
- **askama.** Templates read like HTML, which a reviewer of structure
  likes. A template is text: a word typed into it is on the page without
  a message, and `|safe` is one word. Its errors point at the type, not
  at the line of the template.
- **leptos**, rendering on the server only. It is made for pages that
  also run in the browser, and brings what that needs: 121 crates and a
  module larger than the whole studio is today. In the trial it wrote
  the body of a text field without escaping it.
- **A library, with a check of the gate that forbids its ways around.**
  It could forbid a named function. It could not see a word typed into a
  template or into a macro.

## Consequences

- The builder is ours to write and to keep right: about two hundred
  lines in the trial, more with every element that the pages need.
  **Those lines are where a reviewer has to look**, and they are few
  because nothing else can write markup.
- A page is written in Rust, not in something that looks like HTML. In
  the trial the builder's own code read as lines that alternate between
  fixed markup and text. The handoff of unit 002-01 asks for a builder
  whose own code is written with elements too, so that a fixed piece of
  markup appears in as few places as possible.
- Nothing is learned from a library about HTML that it would have known.
  The checks of structure in the gate are what stands in for that.
- **The size of a page does not depend on this choice**: the page of the
  trial was about 100 KB with every candidate, because of the text that
  it showed.

## Revisit when

- The pages need scripts in the browser. That is another question, and
  it would be asked again from the start.
- The builder grows past what one reviewer reads in one sitting.
