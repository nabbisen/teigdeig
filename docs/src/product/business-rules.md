# Business rules

A business rule is something that must hold because of what teigdeig *is*,
whatever technology carries it. The rules here are the ones that the
system has to enforce or must be built to allow. They are fewer than the
questions that the business still has to answer: those are in [the open
decisions](../requirements/open-decisions.md).

Standing, as on [the goals page](goals.md): **Established**, **Working
assumption**, **Open**. The last column says what 0.1.0 does about a rule.

## Ownership

| # | Rule | Standing | In 0.1.0 |
|---|---|---|---|
| B1 | A tenant owns what it makes: its content, its schemas, its media, its settings, its releases. The platform hosts it and does not own it. | Established | The model has no owner of content other than the tenant |
| B2 | A tenant is known by an identifier that never changes and is never given to another tenant. Names, slugs and hostnames can change. | Established | Kept ([0011](../adr/0011-identifiers.md)) |
| B3 | Who pays for a tenant and who owns it are two questions. Paying gives no ownership of content and no access to it. | Established as a principle; the commercial model is open | Nothing commercial exists. The model has no notion of a paying account, so nothing couples the two |
| B4 | A tenant always has at least one owner among its members. | Established | Kept: the last owner cannot be demoted |
| B5 | Platform-wide things — the starter schemas, for example — are told apart from what a tenant owns. | Established | Kept: the starter pack is code, not rows of a tenant |

## People and access

| # | Rule | Standing | In 0.1.0 |
|---|---|---|---|
| B6 | A person is one principal and may be a member of several tenants. Each membership has its own role. No permission carries from one tenant to another. | Established | Kept ([0010](../adr/0010-authorization.md)) |
| B7 | Nothing is allowed unless a role allows it. | Established | Kept: deny by default |
| B8 | A tenant manages its own members and their roles. | Established | Owners add members and change roles. Removing a member is not built |
| B9 | The people who run the platform have no routine access to a tenant's content. Access for support is an exception: limited in scope and time, given for a stated reason, recorded, and visible to the tenant. | Established | Operators have no permission on content. The exception does not exist: no support access at all |
| B10 | Changes of access, and other sensitive acts, leave a record that the tenant can read. | Established | Not built: no audit log yet. Publications record who requested them |
| B11 | Something that acts by itself — an integration, a key for an interface — has permissions of its own, and never simply those of the person who created it. | Established | Not built: there are no such identities yet |
| B12 | Which roles exist, and what each may do. | Open ([D-03](../requirements/open-decisions.md)) | Four provisional roles: owner, editor, publisher, viewer |
| B13 | Four things are kept apart: **roles** (what a member may do), **entitlements** (what a tenant's plan includes), **quotas** (how much), and **restrictions** (what is held back for safety). A plan never gives a role, visibility across tenants, or any authority over security. | Established as a principle | Only roles exist. Nothing is built that would mix them |

## Sites and hostnames

| # | Rule | Standing | In 0.1.0 |
|---|---|---|---|
| B14 | A hostname belongs to exactly one site at a time. | Established | Kept ([0012](../adr/0012-hostnames.md)) |
| B15 | A hostname serves a tenant's content only after the tenant has shown that it controls the name. | Established | Not built. Only an operator binds a hostname, which stands in for the proof |
| B16 | A hostname that left a tenant cannot be picked up by another in a way that shows the wrong content, even for a moment. | Established | Kept by not allowing removal at all. The design for removal is described in [tenancy](../design/tenancy.md) |
| B17 | Which site answers a request is decided by the platform's own record of hostnames, never by something the request claims. | Established | Kept |
| B18 | The names that the platform uses for itself cannot be bound to a tenant's site. | Established | Kept: reserved hostnames |
| B19 | Whether a tenant has one site or several. | Open ([D-15](../requirements/open-decisions.md)) | The model has sites; every tenant gets exactly one |
| B20 | Which kinds of hostname a tenant may use — a name under the platform's domain, a subdomain of its own, the apex of its domain. | Open ([D-05](../requirements/open-decisions.md)) | Any canonical hostname that is not reserved |

## Content and publication

| # | Rule | Standing | In 0.1.0 |
|---|---|---|---|
| B21 | Content has a kind, and a kind has rules. What does not follow the rules is refused, not repaired. | Established | Kept ([content](../design/content.md)) |
| B22 | Every change to content is attributed to who made it and when, and earlier states are kept. | Established | Kept: revisions are immutable and name their author |
| B23 | Writing, deciding what goes out, and making it public are separate acts with separate permissions. | Working assumption | Kept: save, mark ready, publish |
| B24 | Nothing becomes public except through a publication that an authorized member requested. | Established | Kept ([publication](../design/publication.md)) |
| B25 | A publication is all or nothing. If it fails, the public sees what it saw before. | Established | Kept, and tested at every point of failure |
| B26 | Every publication leaves a record: who asked, what went in, which release came out, when, and how it ended. | Established | Kept |
| B27 | A release is identifiable and never changes. An earlier release can be served again. | Established | Kept |
| B28 | What is not published cannot be reached by the public, by any address. | Established | Kept: the public path cannot reach unpublished content at all |
| B29 | Whether there is a review step, a schedule for publication, or a preview before it. | Open, with the roles ([D-03](../requirements/open-decisions.md)) | One step: "ready". No schedule, no preview |

## The life of a tenant

| # | Rule | Standing | In 0.1.0 |
|---|---|---|---|
| B30 | A tenant can be suspended, and a suspended tenant keeps its data and can be read by its members. | Established | The state and its rule exist; no operation sets it |
| B31 | A failed payment never destroys a tenant's data, and never silently takes its site down. What happens is stated beforehand and comes with a warning and a period of grace. | Established as a principle; the terms are open | Nothing commercial exists |
| B32 | Suspension for a commercial reason and restriction for a reason of security are different things, with different rules. | Established as a principle | One state. To be separated when either becomes real |
| B33 | What a suspended tenant's public site shows. | Open ([D-09](../requirements/open-decisions.md)) | It stays up |
| B34 | A tenant can export its content and leave. The export can be read without teigdeig. | Established | Not built |
| B35 | When a tenant closes, what is kept, for how long, and when it is gone — backups included — is stated and then done. | Established | Not built: nothing is ever deleted |

## What every tenant gets

*Established.* Some things are not features of a plan. Whatever a tenant
pays, or does not pay, it gets:

- the boundary: isolation from every other tenant;
- a secure way to sign in;
- publication that is safe: all or nothing, with a way back;
- its own content, exportable;
- an accessible studio;
- a way to report a problem of security and to be answered.

A design that would make one of these depend on a plan is wrong by this
rule.

## Honesty about limits

| # | Rule | Standing | In 0.1.0 |
|---|---|---|---|
| B36 | A limit that a tenant can run into is stated before the tenant runs into it, and a restriction that can be foreseen comes with a warning. | Established | The limits of 0.1.0 are documented; nobody is warned by the system |
| B37 | An estimate is called an estimate. Figures that will be billed are told apart from figures that are only measured. | Established | Nothing is measured or billed |
| B38 | Nothing is called "unlimited" unless its worst case can be carried. | Established | — |
