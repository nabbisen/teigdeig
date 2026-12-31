# Glossary

Each word has one meaning in this project. Where the code has a type or a
table for it, the name is the same.

**Activation**
: The step of a publication that replaces the pointer of a site, so that
  the site serves another release. It is one conditional write.

**Adapter**
: The code that puts a port on the platform: SQL on D1, the bucket on R2,
  the clock, the random generator. An adapter decides nothing.

**Authoring plane**
: The part of the system where members write content and publish. It runs
  in the `studio` Worker.

**Baseline**
: What teigdeig needs in order to work, on an account of the provider
  that has no method of payment. What cannot be had so is a capability
  that an operator turns on. Proposed in
  [0018](../adr/0018-the-baseline-needs-no-payment.md).

**Bucket of published releases**
: The object store that holds everything the public can read, and nothing
  else. See [its layout](published-layout.md).

**Catalogue of statements**
: The one place where every SQL statement of the system is written. No
  other code can make a statement.

**Contract of a port**
: What a port promises, written once as checks. Both the double and the
  adapter of the port are asked for it.

**Control plane**
: The part of the system that manages tenants, sites, hostnames, principals
  and memberships. It runs in the `studio` Worker.

**Delivery plane**
: The part of the system that answers the public. It runs in the `delivery`
  Worker, which can reach the bucket of published releases and nothing
  else.

**Double**
: What stands behind a port in the native tests: SQLite itself for SQL, a
  map in memory for the bucket. Also called a stand-in.

**Development sign-in**
: The only way to sign in to the studio in 0.1.0: a shared key and a header
  that names the principal. It proves nothing about who is calling, and
  works only in an environment that calls itself `development`.

**Document**
: One thing that the public can read under a path: today a JSON document.
  Its bytes are stored under their digest and never change.

**Entry**
: One piece of content of a tenant, of one schema, with a slug that is
  unique for that schema in the tenant. An entry has revisions.

**Fields**
: The named values of a revision, as the schema defines them.

**Frozen inputs**
: The revisions that a publication publishes, fixed at the moment at which
  it was requested. What changes afterwards belongs to the next
  publication.

**Gate**
: One of the eight checks that a change must pass. See
  [development](../project/development.md).

**Generation**
: The number of times that the pointer of a site was replaced.

**Handoff**
: The package of documents that tells the development team how to
  implement and verify an RFC.

**Head revision**
: The newest revision of an entry.

**Hostname**
: A public name that belongs to exactly one site, written in its one
  canonical spelling.

**Host binding**
: The fact that a hostname belongs to a site. The registry holds it; the
  bucket holds a copy for the public Worker.

**Idempotency key**
: A name that the caller gives to a request to publish. The same key for
  the same site always means the same publication, so the request can be
  repeated safely.

**Manifest**
: The table of contents of a release: every path that it answers, with the
  digest, the size and the type of the document.

**List**
: At most 200 items, with the statement whether those are all. 0.1.0 has
  no way to ask for the next part.

**Member**
: A principal with a role in a tenant.

**Milestone**
: One step of the schedule: a purpose, and exit criteria that can be
  checked, once the owner has authorized it. It is known by its name, and
  gets a version when its release is prepared ([versions and releases](../project/releases.md)).

**Operator**
: A principal who runs the platform: creates tenants, binds hostnames. An
  operator is not a member of any tenant and has no permission on content.

**Permission**
: The name of one kind of action inside a tenant, such as
  `content.write`. Code asks for permissions, never for roles.

**Placement**
: Where the data of a tenant lives. In 0.1.0 every tenant is placed in one
  shared database; the schema is the same for every placement.

**Pointer**
: The one object of a site that says which release it serves. The only
  object of a site that is ever replaced.

**Port**
: What the use cases need from the platform, as a trait: SQL, the bucket,
  the clock, the random generator. A port has one adapter in the Workers
  and one double in the tests.

**Principal**
: Someone, or something, that can sign in. A principal is known by its
  identifier.

**Proof of access**
: A value that exists only where the check "may this principal act in this
  tenant?" was made. A tenant's data cannot be opened without one.

**Probe**
: A Worker that is no part of the product. In the local runtime it asks
  the adapters for everything that their ports promise, and reports. It is
  never deployed.

**Publication**
: One attempt to change what a site serves: to publish a new release, or
  to serve an earlier one again. It moves through its states in one
  direction and ends as `published` or `failed`. It can fail only before
  its activation begins.

**Ready revision**
: The revision of an entry that the next release will contain, if any.

**Registry**
: The database that says who is who and whose is what: principals,
  tenants, sites, memberships and hostnames. It holds no content.

**Release**
: Two things, told apart where both could be meant. A *published
  release* is the immutable result of a publication of a site: a
  manifest and the documents that it names. A *release of teigdeig* is a
  version of the software, such as 0.1.0, that the owner approved
  ([versions and releases](../project/releases.md)). In the pages on
  design, "release" alone is a published release.

**Revision**
: One saved state of an entry. A revision never changes.

**RFC**
: The document that describes a piece of work before it is done: its
  design, its acceptance criteria and, afterwards, its evidence.

**Role**
: A named set of permissions. The roles of 0.1.0 — owner, editor,
  publisher, viewer — are provisional.

**Schema**
: The description of a kind of content: its fields, and the rules for
  each. A version of a schema never changes.

**Series 0**
: Every version whose first number is 0. Nothing is promised to stay
  compatible by the number, and the series has no end of its own: after
  0.9.0 comes 0.10.0. It ends by the owner's explicit decision and by nothing else.

**Session**
: A proof of access together with where the tenant's data lives: what a
  request to a tenant's address works with. It is made in one place, from
  one statement, and lives for one request.

**Site**
: One public presence of a tenant: its hostnames, its pointer, its
  releases. In 0.1.0 a tenant has one.

**Slug**
: A short name for people, in lower case, safe in a path. Slugs can
  change; identifiers cannot.

**Studio**
: Where members and operators work: the authenticated Worker and its
  interface.

**Tenant**
: An organisation or a person that owns content. A boundary of ownership
  and of security.

**Tenant data**
: What a tenant made: entries, revisions, publications, releases. It lives
  apart from the registry.

**Visitor**
: Somebody who reads a tenant's site. A visitor never meets teigdeig and
  is the person it is all for ([the people](../product/people.md)).
