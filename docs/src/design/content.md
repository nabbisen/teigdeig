# Content

The content model of 0.1.0 is deliberately small: typed entries with
immutable revisions, checked against a versioned schema. It is enough to
make publication real, and it grows by decision
([0004](../adr/0004-own-content-core.md)).

## Schemas

A *schema* describes one kind of content: its fields, and the rules for
each. A schema has versions, and a version never changes after it was
used; a change is a new version.

In 0.1.0 the schemas are a fixed starter pack that every tenant shares —
the same dough for every parcel:

| Schema | Field | Kind | Required | Rule |
|---|---|---|:-:|---|
| `article` v1 | `title` | text | ✓ | One line, at most 200 characters |
| | `summary` | text | | One line, at most 500 characters |
| | `body` | text | ✓ | Several lines, at most 60,000 characters |
| `event` v1 | `title` | text | ✓ | One line, at most 200 characters |
| | `venue` | text | | One line, at most 200 characters |
| | `seats` | integer | | From 0 to 1,000,000 |
| | `online` | boolean | ✓ | |

The pack exists to exercise the model with more than one kind of field. It
is not a statement about what teigdeig is for. Schemas that a tenant
defines for itself are a later step, and they will use the same rules of
validation.

## Validation

Validation is strict and repairs nothing.

- A field that the schema does not name is **refused**, not dropped.
- A value of the wrong kind is refused. Text is not turned into a number,
  and a number is not turned into text.
- A required field must be present, and a required text must contain
  something other than white space.
- A field that is absent, and a field that is `null`, are the same: the
  entry does not have it.
- The length of a text is counted in characters, not in bytes.
- Stored text is plain, by [one rule](#the-rule-for-text) for every text
  that people write.
- **Every problem of an input is reported**, not only the first, each under
  the name of its field.

A value of the type `Fields` can only be made by validating, so code that
holds one knows that it is valid for the schema it was checked against.

The stored form of the fields is JSON with the names in alphabetical order
and no spaces. The same fields always give the same bytes, which is what
lets a published document be identified by its digest.

The interface is as strict about the request as validation is about the
fields: a body is one JSON object, and an object that names a member twice
is refused, at any depth. Two programs that read such an object could each
take another of the two values.

### The rule for text

One rule holds for every text that is stored — the fields of content, and
the names of tenants and principals:

- A text has **no control character**.
- A text of **one line** has no line break of any kind and no tab.
- A text of **several lines** may have line feeds and tabs. Its lines end
  with a line feed alone: a carriage return is refused, and so is every
  other character that ends a line for some program — the vertical tab,
  the form feed, the "next line", the separators of lines and paragraphs.

**Nothing is repaired.** A text that breaks the rule is refused, and the
refusal names the character by its number, because the person who wrote it
often cannot see it. What was stored is then exactly what was sent, and the
digest of a document says something about what its author wrote.

Two consequences are owed to the pages of the studio, and are written
into the RFC of that milestone (RFC 002, in `rfcs/`): a form in a browser
sends its line breaks as carriage return and line feed, so the page that
submits a text has to send line feeds; and characters that change the
direction of text or cannot be seen are accepted today, which is a
question to settle before such text is shown to people.

## Entries and revisions

```text
entry ── schema, slug, head revision, ready revision
  ├─ revision 1 ── schema version, fields, author, time    (never changes)
  ├─ revision 2
  └─ revision 3 ◄─ head
        ▲
        └─ ready: the revision that the next release contains
```

- An **entry** belongs to one tenant and one schema. Its slug is unique
  for that schema in the tenant, and is what its public path is made of.
- A **revision** is one saved state of the entry. It records the version of
  the schema that it was checked against, its fields, who saved it and
  when. It never changes.
- The **head** is the newest revision.
- The **ready revision** is the one that the next release will contain. It
  may be any revision of the entry, or none.

Three separate acts, each with its own permission:

| Act | Changes | Permission |
|---|---|---|
| Save a revision | The head | `content.write` |
| Mark a revision ready | What the next release will contain | `content.mark-ready` |
| Publish | What the public sees | `publication.request` |

Saving does not change what is ready, and marking does not change what is
public. An editor can keep writing while an earlier revision stays the one
that is published, and the person who decides what goes out sees exactly
which revision they decide on.

To take an entry off the site, mark *no* revision ready and publish. The
entry and its revisions stay; the next release does not contain it.

### Two people, one entry

A request to save names the revision that its author was looking at:
`based_on`. The statement that advances the head carries that number as a
condition. If somebody else saved in the meantime, nothing is written, and
the answer says where the head is now. Nobody's work is overwritten
silently.

- **The answer is the revision that this request wrote**: the one after
  `based_on`, with its own fields. If a third person saved again before
  the answer was made, the entry's head is further on, and the answer says
  both — it never shows somebody else's text as what the caller saved.
- **A `based_on` that the entry never had** — zero, or a number beyond the
  head — is an invalid value (422), not a conflict: no waiting and no
  reloading makes it right.
- **A `based_on` that is behind the head** is the conflict (409), and names
  the head.

The same pattern is used wherever a caller can run into a rule — a slug
that is taken, a revision that moved, a publication that is in progress:
the rule is a condition inside the statement, and the caller is told by
the number of rows that changed. The constraints of the schema are the
second line of defence, not the way a caller is answered.

## Content and publication

When a publication is requested, the ready revision of every entry is
*frozen* for it, in the same transaction that accepts the request. What is
saved or marked afterwards belongs to the next publication.

Each frozen revision is validated again, against the version of the schema
that it names, before anything is built. A revision that is no longer valid
ends the publication as failed with `invalid-content`, and the site is not
touched. [Publication](publication.md) has the steps.

## Limits of 0.1.0

| What | Limit | Why |
|---|---|---|
| Stored fields of one revision | 256 KiB | A revision is read whole. The schemas of the starter pack allow nothing larger, and a test holds them to it |
| Entries that a release can contain | 200 | A publication runs inside one request |
| Stored fields of all entries of a release | 8 MiB | The same |
| Items in a list | 200 | Lists are not paged yet. A list says whether it is complete |

## What does not exist yet

Each of these is a decision or scheduled work, not an oversight:

- **Schemas of a tenant's own**, and more kinds of fields: dates, lists,
  choices, references to other entries, structured or rich text.
- **Media.** Images and files need their own storage, their own checks and
  their own limits.
- **Languages.** Whether an entry has translations, and how a release
  presents them, depends on the product's first use.
- **Changing a slug, and deleting an entry.** Both change public paths and
  need rules for what happens to them.
- **Scheduling and review.** "Ready" is one step. Whether more steps are
  needed — a review, a time of publication — is decided with the roles.

Entries are listed newest first, by the time at which they were made, and
there is no other order and no search yet.
