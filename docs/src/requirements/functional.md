# Functional requirements

What the system does, by capability. [The index](index.md) explains the
columns *Standing* and *State*.

## Tenants

| ID | Requirement | Standing | State |
|---|---|---|---|
| F-TEN-1 | A tenant is created with an identifier that never changes, a first owner, and its first site. | Established | Built |
| F-TEN-2 | A tenant's identifier is the only key of authorization. Its name, its slug and its hostnames never are. | Established | Built |
| F-TEN-3 | Everything that a tenant owns carries the tenant's identifier, and what belongs to the platform is told apart. | Established | Built |
| F-TEN-4 | The tenant's boundary holds for every way of reaching data: single reads, lists, references between things, actions on many things, exports, previews, media. | Established | Built for what exists: reads, lists and references. That a reference cannot cross tenants is held by the schema and by no test yet (RFC 003, accepted and not built yet) |
| F-TEN-5 | A tenant has a state — at least: being set up, active, suspended, closing, closed — and every change of state is permitted, recorded and has stated effects. | Established | Partly: active and suspended exist, and the rule of suspension. No operation changes the state |
| F-TEN-6 | Suspension states its effect on signing in, on editing, on keys, on hostnames, on the public site, on running work and on export. Nothing is silently deleted or exposed. | Established; the effect on the public site is open ([D-09](open-decisions.md)) | Partly: members can read and cannot change. Planned: *Operations* |
| F-TEN-7 | A tenant can be created by somebody who is not an operator. | Open ([D-07](open-decisions.md)) | Operators create tenants |
| F-TEN-8 | Where a tenant's data is placed can change without changing its identifier or its public addresses. | Working assumption | Built as a property of the schema; no tenant has been moved |
| F-TEN-9 | A tenant can have more than one site. | Open ([D-15](open-decisions.md)) | The model has sites; a tenant gets exactly one |
| F-TEN-10 | A tenant can be closed: its keys are revoked, its hostnames released safely, its data exported and then removed as stated. | Established | Planned: *Operations* |

## People and signing in

| ID | Requirement | Standing | State |
|---|---|---|---|
| F-IDN-1 | A person signs in, signs out, and can recover access, in a way that is secure and accessible. | Established; the method is open ([D-04](open-decisions.md)) | Planned: *Identity and membership*. Today: the development sign-in |
| F-IDN-2 | A person is one principal and can be a member of several tenants, with a role in each. | Established | Built |
| F-IDN-3 | The tenant that a person is working in is always visible, and changing it is an explicit act. | Established | Built in the interface for programs: every address names its tenant. Planned for pages: *The studio's first pages* |
| F-IDN-4 | A member is invited to a tenant and a role. An invitation expires, can be withdrawn, can be used once, and only by the person it was meant for. | Established | Planned: *Identity and membership*. Today an owner adds a principal that exists |
| F-IDN-5 | A member can be removed, and loses access at once. | Established | Planned: *Identity and membership* |
| F-IDN-6 | A session has a limited life, can be ended by its owner, and ends when the access behind it ends. | Established | Planned: *The studio's first pages* |
| F-IDN-7 | Roles with much power need a second factor. | Established as a direction | Planned: *Identity and membership* |
| F-IDN-8 | Ownership of a tenant can be handed over, and a tenant never loses its last owner. | Established | Partly: an owner can make another owner, and the last owner cannot be demoted. No transfer as one act |
| F-IDN-9 | Something that is not a person — an integration — acts with a key of its own, with its own narrow permissions, an expiry and a record of use. | Established | Later |
| F-IDN-10 | Somebody who serves several tenants — an agency — gets access tenant by tenant, from each tenant, with an expiry. Never by inference. | Established as a rule; whether it is a feature is open | Works as ordinary membership. Nothing special is built |

## Authorization

| ID | Requirement | Standing | State |
|---|---|---|---|
| F-AUT-1 | Nothing is allowed unless a permission allows it. | Established | Built |
| F-AUT-2 | Every operation is checked on the server, at the place where data is opened — not in the interface alone. | Established | Built: data cannot be opened without the check |
| F-AUT-3 | Each thing that a request names by an identifier is checked to belong to the tenant of the request. | Established | Built |
| F-AUT-4 | A request cannot set what it may not set: only named fields are accepted. | Established | Built: unknown members are refused |
| F-AUT-5 | "Not yours" and "does not exist" are one answer. | Working assumption | Built |
| F-AUT-6 | Managing members, hostnames, keys, schemas and publication each need their own permission. | Established | Partly: members, content, marking ready and publication. The others do not exist yet |
| F-AUT-7 | The operators of the platform are not members, and have no permission on a tenant's content. | Established | Built |
| F-AUT-8 | Access for support is requested for a reason, limited in time, recorded, and visible to the tenant. | Established | Planned: *Operations*. Today there is none |
| F-AUT-9 | A tenant can require that who writes is not who publishes. | Established as an option | Possible today by giving roles; not enforceable as a rule |
| F-AUT-10 | Which roles exist. | Open ([D-03](open-decisions.md)) | Four provisional roles |

## Content

| ID | Requirement | Standing | State |
|---|---|---|---|
| F-CNT-1 | Content has a kind, described by a schema with fields, their types and their rules. | Established | Built, with two starter schemas |
| F-CNT-2 | A schema has versions. A version that was used never changes, and content records which version it follows. | Established | Built. Nothing yet fails when a released version is changed (RFC 003, accepted and not built yet) |
| F-CNT-3 | The server validates all content: types, required fields, sizes, structure. What does not fit is refused, with every problem named. | Established | Built |
| F-CNT-4 | An entry has an identifier that never changes, apart from its slug and its path. | Established | Built |
| F-CNT-5 | Every saved state is a revision that never changes, and names its author, its time and its schema version. | Established | Built |
| F-CNT-6 | Nobody's work is overwritten silently: a save that is based on an old state is refused and says where the entry stands. | Established | Built |
| F-CNT-7 | Unpublished content is never reachable from the public side. | Established | Built |
| F-CNT-8 | A tenant defines kinds of content of its own, within limits that keep the platform safe. | Established as a direction; the extent is open ([D-01](open-decisions.md)) | Planned: *Content model and workflow* |
| F-CNT-9 | Fields of more kinds: dates, choices, lists, references to other entries, structured text. | Established | Planned: *Content model and workflow* |
| F-CNT-10 | A reference leads only to something of the same tenant, or to something that the platform shares. | Established | Planned with F-CNT-9 |
| F-CNT-11 | A change of a schema has a stated effect on content that exists. Nothing is reinterpreted silently. | Established | Planned with F-CNT-8 |
| F-CNT-12 | Content states its language, apart from the language of the studio. What a missing translation means is defined before content in several languages is delivered. | Established | Planned: *Content model and workflow* |
| F-CNT-13 | An entry can be renamed, archived and deleted, with stated effects on what is public. | Established | Planned: *Content model and workflow*. Today nothing is deleted; an entry is taken off the site by marking no revision ready |
| F-CNT-14 | Content can be searched. | Open ([D-01](open-decisions.md)) | Later |

## Writing and review

| ID | Requirement | Standing | State |
|---|---|---|---|
| F-EDT-1 | A member creates an entry, saves it, and comes back to it. | Established | Built in the interface for programs. Planned for pages: *The studio's first pages* |
| F-EDT-2 | The studio shows whether work is unsaved, saved, in conflict or failed. | Established | Planned: *The studio's first pages* |
| F-EDT-3 | Saving, deciding what goes out, and publishing are different acts, and look different. | Working assumption | Built as three operations |
| F-EDT-4 | Before publishing, a member sees exactly what will become public. | Established | Partly: the ready revision of each entry can be read. Planned as a page: *The studio's first pages* |
| F-EDT-5 | Earlier revisions can be read and compared, and one of them can be made the content again. | Established | Partly: any revision can be read and marked ready. No comparison |
| F-EDT-6 | A step of review: content is submitted, commented, approved or sent back, and approval alone never publishes. | Open ([D-03](open-decisions.md)) | One step: "ready" |
| F-EDT-7 | A draft or a release can be looked at before it is public, at an address that is hard to guess, expires and belongs to the tenant. | Established | Planned: *Content model and workflow* |

## Media

| ID | Requirement | Standing | State |
|---|---|---|---|
| F-MED-1 | Images and files can be uploaded, belong to a tenant, and can be referenced from content. | Established | Planned: *Media* |
| F-MED-2 | Large files go directly to storage, with a permission that is short-lived and valid for one object and one operation. | Established | Planned: *Media* |
| F-MED-3 | A file is checked before it can be published: size, declared type against actual type, the tenant's quota. | Established | Planned: *Media* |
| F-MED-4 | A file that is not published cannot be reached by an address that can be guessed or that lasts. | Established | Planned: *Media* |
| F-MED-5 | Replacing a file makes a new version. A release keeps the exact version that it was published with. | Established | Planned: *Media*; the release format is already content-addressed |
| F-MED-6 | Which types of files are allowed, how large, and whether they are scanned or transformed. | Open ([D-01](open-decisions.md)) | — |

## Publication

| ID | Requirement | Standing | State |
|---|---|---|---|
| F-PUB-1 | A member with the permission requests a publication. Nothing becomes public in any other way. | Established | Built |
| F-PUB-2 | What a publication contains is fixed at the moment of the request. | Working assumption | Built |
| F-PUB-3 | A publication is all or nothing. Until every object is written and verified, the public sees the earlier release; if anything fails, it keeps seeing it. | Established | Built |
| F-PUB-4 | A release is identifiable, immutable and never overwritten. | Established | Built |
| F-PUB-5 | Before anything is built, the content is checked again against its schemas. | Established | Built. Checks of references, media and languages come with those features |
| F-PUB-6 | A publication records who requested it, what went in, which release came out, when, and how it ended. | Established | Built |
| F-PUB-7 | An earlier release can be served again, after it has been verified again. | Established | Built |
| F-PUB-8 | Repeating a request never publishes twice. | Established | Built |
| F-PUB-9 | A publication that was interrupted is continued, never left in between. | Established | Partly: it continues when its request is repeated. Nothing continues it in the background |
| F-PUB-10 | Content can be withdrawn from the public. An emergency withdrawal is possible and takes effect within a stated time. | Established | Partly: publishing without the entry withdraws it. No emergency path. Planned: *Hostnames and delivery* |
| F-PUB-11 | How long a publication, a withdrawal or a return to an earlier release takes to be seen everywhere is stated and tested. | Established | Partly: without a cache, the next request sees it. To be stated again with a cache ([D-16](open-decisions.md)) |
| F-PUB-12 | A publication can be scheduled for a time. | Open ([D-03](open-decisions.md)) | Later |
| F-PUB-13 | Releases of any size can be published. | Established | Partly: at most 200 entries and 8 MiB, because a publication runs inside one request. Planned: *Content model and workflow* |
| F-PUB-14 | Objects that no retained release needs are removed, with a trial run and a record. | Established | Planned: *Operations*. Today nothing is removed |

## Delivery

| ID | Requirement | Standing | State |
|---|---|---|---|
| F-DLV-1 | The public reads a tenant's published content at the tenant's hostname. | Established | Built |
| F-DLV-2 | Which tenant answers is decided by the hostname of the request and the platform's own record. Nothing that a request claims — a header, a parameter, a path — decides it. | Established | Built |
| F-DLV-3 | The public interface exposes released content only, in a documented format with documented behaviour for caching and for "not found". | Established | Built, as a provisional contract ([0016](../adr/0016-provisional-public-contract.md)) |
| F-DLV-4 | What cannot be verified is not served. | Working assumption | Built |
| F-DLV-5 | The public site keeps answering while the studio or its databases are unavailable. | Established | Built by construction: delivery needs neither |
| F-DLV-6 | What the public gets — structured content for programs, web pages for people, or both. | Open ([D-01](open-decisions.md)) | JSON documents |
| F-DLV-7 | Answers are cached, with keys that contain the tenant and the release, and never across tenants. | Established | Planned: *Hostnames and delivery*. Today nothing is cached |
| F-DLV-8 | Large documents are streamed and never held in memory. | Established | Built |
| F-DLV-9 | Lists in the public interface are paged, and the interface has a version and a policy for changing it. | Established | Partly: the version is in the path. One index without pages. Planned: *Content model and workflow* |
| F-DLV-10 | Published content can be delivered to signed-in readers only. | Open ([D-01](open-decisions.md)) | Not planned |

## Hostnames

| ID | Requirement | Standing | State |
|---|---|---|---|
| F-HST-1 | A hostname has one canonical spelling, and belongs to at most one site. | Established | Built |
| F-HST-2 | A tenant asks for a hostname and is told which records to set in its DNS. | Established | Planned: *Hostnames and delivery* |
| F-HST-3 | A hostname serves nothing before the tenant has proved control of it and its certificate is valid. | Established | Planned: *Hostnames and delivery*. Today an operator binds |
| F-HST-4 | The states of a hostname — requested, waiting for proof, waiting for a certificate, active, failed, removed — are tracked and shown, apart from the state of the tenant. | Established | Planned: *Hostnames and delivery* |
| F-HST-5 | A hostname can be removed or moved, and from then on shows nothing of its former site — not from a cache and not by a delayed write. | Established | Planned: *Hostnames and delivery*. Today a binding is permanent |
| F-HST-6 | Problems with a hostname — its proof, its certificate, its DNS — are detected and shown. | Established | Planned: *Hostnames and delivery* |
| F-HST-7 | Every tenant has a hostname that works without a domain of its own. | Working assumption; needs a domain of the platform ([D-06](open-decisions.md)) | Planned: *Hostnames and delivery* |
| F-HST-8 | Which kinds of hostname are offered. | Open ([D-05](open-decisions.md)) | Any hostname that is not reserved |

## Interfaces for programs

| ID | Requirement | Standing | State |
|---|---|---|---|
| F-API-1 | Errors have one stable, documented shape, and each kind of error has a name that does not change. | Established | Built |
| F-API-2 | Requests are limited in size, and lists in length. | Established | Built |
| F-API-3 | An operation that must not happen twice accepts a key that makes repeating it safe. | Established | Built for publication. Binding a hostname can be repeated as it is. A tenant and an entry are refused the second time by their slug, and the refusal of a tenant names it. A principal has no such name: a repeated request makes a second one |
| F-API-4 | A documented interface for reading and writing a tenant's content with a key of the tenant. | Established | Later, with F-IDN-9. The interface of 0.1.0 is for development and promises nothing |
| F-API-5 | The interface is described in a form that a machine can check. | Established | Later, with F-API-4 |
| F-API-6 | A tenant is told about events — a publication, for example — by signed calls to an address that it chose. | Established as a direction | Later |

## The studio for people

| ID | Requirement | Standing | State |
|---|---|---|---|
| F-UI-1 | Everything that a member needs can be done in pages in a browser, without a program of one's own. | Established | Planned: *The studio's first pages*, and each milestone after it |
| F-UI-2 | A page shows little, and what it shows is what the next step needs. More is available to those who ask for it. | Established | Planned: *The studio's first pages* |
| F-UI-3 | Acts that differ in effect differ in name and in look: save, mark ready, publish, withdraw, delete. | Established | Planned: *The studio's first pages* |
| F-UI-4 | An act that cannot be undone asks first, and names the tenant that it affects. | Established | Planned: *The studio's first pages* |
| F-UI-5 | An error says what happened and what can be done, in the user's words. | Established | Planned: *The studio's first pages* |
| F-UI-6 | The studio works on a desktop and on a tablet; the essential tasks work on a phone. | Established | Planned: *The studio's first pages* |
| F-UI-7 | The operators have pages for tenants, hostnames, usage and incidents. | Established | Planned: *Operations* |

## Records

| ID | Requirement | Standing | State |
|---|---|---|---|
| F-AUD-1 | These leave a record that cannot be changed: signing in and failing to, a refusal across tenants, changes of roles, keys, hostnames, publications, withdrawals, exports, access for support. | Established | Partly: publications are recorded. Planned: *The studio's first pages* |
| F-AUD-2 | A tenant's owners can read the record of their tenant. | Established | Planned: *The studio's first pages* |

## Usage and limits

| ID | Requirement | Standing | State |
|---|---|---|---|
| F-USE-1 | What each tenant uses is measured: requests, storage, publications, work in the background. | Established | Planned: *Operations* |
| F-USE-2 | Each tenant has limits, and the platform has limits that protect everybody. A tenant that uses much cannot starve the others. | Established | Planned: *Operations*. Today there are fixed limits on sizes only |
| F-USE-3 | Requests are limited in rate where they are expensive or sensitive: signing in, changing, uploading, binding hostnames. | Established | Planned: *Hostnames and delivery* and *Identity and membership* |
| F-USE-4 | What a plan includes, and what is charged. | Open ([D-07](open-decisions.md)) | — |

## Leaving

| ID | Requirement | Standing | State |
|---|---|---|---|
| F-EXP-1 | A tenant's owner can export the tenant: content, schemas, references, media, with a manifest of formats and checksums. Never credentials. | Established | Planned: *Operations* |
| F-EXP-2 | An export can be read without teigdeig, in documented formats. | Established | Planned: *Operations* |
| F-EXP-3 | Content can be imported. | Established as a direction | Later |
