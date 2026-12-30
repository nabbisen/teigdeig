# The idea

## A parcel and a dough

A *teig* is a parcel of land. It has a boundary, and it has an owner. What
grows on it belongs to that owner, and a neighbour does not walk across it.

*Deig* is dough. Every loaf starts from the same few ingredients and the
same craft, and still no two bakers sell the same bread. Once a loaf is
baked, it is what it is: it does not turn back into dough, and it does not
change on the shelf.

teigdeig is both at once:

> Every tenant is a parcel of its own, and every parcel's content is shaped
> from the same shared foundation, then baked into something distinct.

## Four ideas that follow

**Shared capabilities.** There is one system, one code base and one way of
doing each thing: one way to write content, one way to publish, one way to
answer the public. A tenant does not get a copy of the software; it gets a
place in it. What is improved is improved for everyone.

**Independent ownership.** A tenant is a boundary of ownership and of
security, not a label on a row. Its content, its members and its public
addresses belong to it. Nothing crosses the boundary by mistake, and the
system is built so that crossing it is hard to write, not only forbidden.
The people who run the platform are not members of a tenant and cannot read
its content.

**Meaningful customisation.** The dough is shared, the bread is the
tenant's. A tenant decides what it publishes, under which names and on
which hostname. Customisation is offered where it means something to the
tenant and its readers, and it never weakens the boundary or the shared
foundation. Today that is content and hostnames; content types and
presentation of a tenant's own come later, by decision.

**Reliable publications.** Publishing is baking. A publication takes what a
tenant marked ready, makes a *release* from it, checks the release, and
then makes it the one that the site serves, in a single step. A release
never changes afterwards. The public never sees half of a change, a failed
publication leaves the site exactly as it was, and going back to an earlier
release is the same single step.

## The words

These words are used in one sense only, everywhere in the project.

| Word | Meaning |
|---|---|
| **Tenant** | An organisation or a person that owns content: the parcel. |
| **Site** | One public presence of a tenant: a set of published documents with its own hostnames. |
| **Hostname** | A public name, such as `www.example.org`, that belongs to exactly one site. |
| **Principal** | Someone, or something, that can sign in. |
| **Member** | A principal with a role in a tenant. |
| **Role** | A named set of permissions inside a tenant. |
| **Operator** | A principal who runs the platform. An operator is not a member of any tenant. |
| **Schema** | The description of a kind of content: its fields and their rules. |
| **Entry** | One piece of content that follows a schema. |
| **Revision** | One saved state of an entry. A revision never changes. |
| **Ready** | The revision of an entry that the next release will contain. |
| **Publication** | One attempt to change what a site serves. |
| **Release** | The immutable result of a publication: a set of documents and their table of contents. |
| **Pointer** | The one small object that says which release a site serves. |

[The glossary](../reference/glossary.md) has the full list.

## What it is not

teigdeig is not a website builder, not a hosting service for arbitrary
programs, and not a general database. [The goals and
non-goals](goals.md) draw the line.
