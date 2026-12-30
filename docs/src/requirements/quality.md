# Quality requirements

How well the system must do what it does. [The index](index.md) explains
the columns *Standing* and *State*.

Numbers on this page that come from the starting documents are targets to
measure against. None of them has been measured yet
([validation](../design/validation.md)).

## Security

[Security and the threat model](../design/security.md) describes the
mechanisms. The requirements about what is allowed are with [the
functional requirements](functional.md#authorization).

| ID | Requirement | Standing | State |
|---|---|---|---|
| Q-SEC-1 | Isolation between tenants is tested, not assumed: with at least two tenants whose names and content collide, on every path, at every release. | Established | Built for every path that exists |
| Q-SEC-2 | The public side cannot reach unpublished data, by construction and not only by checks. | Working assumption | Built |
| Q-SEC-3 | A session is a cookie that scripts cannot read and that is sent only over HTTPS and only to the studio; it has a limited life, is replaced at sign-in and when access changes, and can be revoked. | Established | Planned: *The studio's first pages* |
| Q-SEC-4 | A request that changes something is protected against forgery: by a token and by a check of where it comes from. | Established | Planned: *The studio's first pages* |
| Q-SEC-5 | What a tenant writes is never executed: it is encoded wherever it is shown, and the studio has a content security policy that allows no script of unknown origin. | Established | Partly: the only output is JSON, served with a policy that allows nothing. Planned for pages: *The studio's first pages* |
| Q-SEC-6 | SQL is static text with bound parameters. Sorting and filtering choose from fixed lists. | Established | Built |
| Q-SEC-7 | Secrets are never in the repository, in a log or in an answer. They live in the platform's store for secrets and can be replaced. | Established | Partly: one development key, kept as a digest. Planned: *Identity and membership* |
| Q-SEC-8 | The system calls nothing outside itself on behalf of a request, unless the destination is on a list. | Established | Built: it calls nothing |
| Q-SEC-9 | Dependencies are pinned, audited for vulnerabilities and licences, and few. A build takes nothing from the network that was not pinned and checked. | Established | Built |
| Q-SEC-10 | An answer to a failure reveals nothing internal. | Established | Built |
| Q-SEC-11 | Requests are limited in rate and in cost, so that nobody can exhaust the service or the platform's budget. | Established | Planned: *Hostnames and delivery*, *Operations* |
| Q-SEC-12 | An uploaded file is hostile until checked. | Established | Planned: *Media* |
| Q-SEC-13 | The threat model is kept current, and security is reviewed at every release. | Established | Built as a step of the release |
| Q-SEC-14 | Before the first real tenant, somebody who did not build the system reviews its security and tries to break it. | Established | Planned: *Hardening* |

## Privacy

| ID | Requirement | Standing | State |
|---|---|---|---|
| Q-PRV-1 | Data has a class — public, private to a tenant, confidential to the platform, secret — and each store says which classes it may hold. | Working assumption | Partly: the bucket holds public data only, by construction. The classes are not written down for the databases |
| Q-PRV-2 | As little personal data as possible is kept. | Established | Built: a display name for each principal, and nothing else |
| Q-PRV-3 | Logs contain no credential, no token, no body of a request and no private content. | Established | Partly: the Workers log failures of the stores and nothing of a request. There is no written rule for logs |
| Q-PRV-4 | What is kept, for how long, and when it is gone — backups included — is stated and then done. | Established | Planned: *Operations* |
| Q-PRV-5 | Which laws apply, and where data may be. No claim about compliance or residency is made before that is known. | Open ([D-12](open-decisions.md)) | No claim is made |

## Reliability

| ID | Requirement | Standing | State |
|---|---|---|---|
| Q-REL-1 | The public keeps getting the last verified release, whatever happens to the studio, to a database or to a publication. | Established | Built |
| Q-REL-2 | Every operation that takes more than one step can be interrupted at any step and repeated safely. | Working assumption | Built: creating a tenant, binding a hostname, publishing |
| Q-REL-3 | Work that runs in the background can be delivered twice without doing its effect twice. Retries are bounded. | Established | Partly: there is no background work. Publication is already repeatable |
| Q-REL-4 | A failure says which part failed: the public side, the studio, or the control of the platform. | Established | Planned: *Operations* |
| Q-REL-5 | How available the service promises to be, and what support answers when. | Open ([D-14](open-decisions.md)) | No promise is made |

## Speed and scale

| ID | Requirement | Standing | State |
|---|---|---|---|
| Q-PRF-1 | Targets for the public side: half of the cached answers within 50 ms and 95 % within 150 ms; 95 % of the others within 250 ms. Measured from several regions, with a statement of what the measurement includes. | Working assumption | Planned: *Evidence on the real platform* |
| Q-PRF-2 | At least 95 % of public reads are answered from a cache when the load is mostly reads. | Working assumption | Planned: *Hostnames and delivery* |
| Q-PRF-3 | The design is tested with 10, 100 and 1,000 tenants, with uneven load between them, with 99 and with 90 reads for each write, and at twice the expected peak. | Working assumption | Planned: *Hardening* |
| Q-PRF-4 | No request holds a large object in memory, and every input has a stated largest size. | Established | Built |
| Q-PRF-5 | The Workers stay small: at most 256 KiB compressed for the public one, 512 KiB for the studio. | Working assumption | Built: the `wasm` gate |
| Q-PRF-6 | The load of one tenant does not slow the others. | Established | Planned: *Operations*, and the decision about where tenant data lives ([D-10](open-decisions.md)) |
| Q-PRF-7 | Growth of data is watched, and data is moved well before a limit of the platform is reached. | Established | Planned: *Operations* |

## Cost

| ID | Requirement | Standing | State |
|---|---|---|---|
| Q-CST-1 | What a public request and a publication cost is known: first as arithmetic, then as measurement. | Established | Partly: [the arithmetic for a request](../design/delivery.md#what-a-request-costs). Planned: *Evidence on the real platform* |
| Q-CST-2 | Cost can be attributed to a tenant, meter by meter. | Established | Planned: *Operations* |
| Q-CST-3 | A model of cost for 10, 100 and 1,000 tenants exists before anything is priced, and includes more than the platform's bill. | Established | Planned: *Evidence on the real platform* for the platform's part |

## Accessibility

| ID | Requirement | Standing | State |
|---|---|---|---|
| Q-ACC-1 | The studio meets WCAG 2.2 at level AA. This is shown by automated checks and by use with a keyboard and with a screen reader — not by a claim. | Established; the level is a working assumption | Planned: from the first page, in *The studio's first pages* |
| Q-ACC-2 | Everything works with a keyboard alone; focus is visible; nothing is told by colour alone; pages work enlarged and on narrow screens; targets are large enough; changes of state are announced; motion can be reduced. | Established | Planned: *The studio's first pages* |
| Q-ACC-3 | A form names each field, says what is wrong at the field, and keeps what was typed. | Established | Planned: *The studio's first pages*. The interface for programs already names every problem by its field |
| Q-ACC-4 | Signing in does not depend on a puzzle, on sight, or on memory alone. | Established | Planned: *Identity and membership* |
| Q-ACC-5 | What the platform renders for the public is accessible. | Established; applies if the platform renders pages ([D-01](open-decisions.md)) | — |
| Q-ACC-6 | Before the first real tenant, accessibility is audited by somebody independent. | Established | Planned: *Hardening* |

## Languages

| ID | Requirement | Standing | State |
|---|---|---|---|
| Q-LNG-1 | The language of the studio and the language of content are independent. | Established | Planned: *The studio's first pages* and *Content model and workflow* |
| Q-LNG-2 | Every text that a person reads comes from a catalogue of messages. No sentence is assembled from fragments in code. | Working assumption | Planned: *The studio's first pages* |
| Q-LNG-3 | The studio speaks at least two languages from its first page, so that the mechanism is real. | Working assumption; which languages is open ([D-02](open-decisions.md)) | Planned: *The studio's first pages* |
| Q-LNG-4 | Dates, times and numbers are shown as the user's language expects, and a time always says which zone it is in. | Established | Planned: *The studio's first pages*. The interface for programs gives times in UTC |
| Q-LNG-5 | Languages written from right to left. | Open, with [D-02](open-decisions.md) | Later |

## Operation

| ID | Requirement | Standing | State |
|---|---|---|---|
| Q-OPS-1 | Every request has an identifier that appears in its log lines and in the answer to an error, so that a report can be matched to what happened. | Established | Planned: *The studio's first pages* |
| Q-OPS-2 | Logs are structured and name the tenant, the kind of route and the release. | Established | Planned: *Operations* |
| Q-OPS-3 | For each tenant, the numbers that matter can be seen: requests, errors, publications, storage. | Established | Planned: *Operations* |
| Q-OPS-4 | An alert is something that somebody can act on, and says how. | Established | Planned: *Operations* |
| Q-OPS-5 | Production and everything else are separate accounts. | Established | Planned: *Evidence on the real platform*, with an account that is not production ([D-06](open-decisions.md)) |
| Q-OPS-6 | The resources of the platform are described in files in the repository, and each resource is managed by one tool. | Established | Partly: the bindings of both Workers. Planned: *Evidence on the real platform* |
| Q-OPS-7 | A deployment can be taken back. A change of a schema is made in steps that the running version survives. | Established | Planned: *Evidence on the real platform* |
| Q-OPS-8 | Somebody who did not build the system can, from the documentation alone, set up a tenant, find out why a hostname fails, restore a backup, bring back a release and export a tenant. | Established | Planned: *Hardening* |

## Recovery

| ID | Requirement | Standing | State |
|---|---|---|---|
| Q-REC-1 | At most 24 hours of data can be lost, and service is back within one hour. | Working assumption | Planned: *Operations* |
| Q-REC-2 | Backups exist outside the platform's own recovery, and restoring them is rehearsed. | Established | Planned: *Operations* |
| Q-REC-3 | A release can be built again from the records, and gives the same bytes. | Working assumption | Built as a property; there is no command for it |
| Q-REC-4 | One tenant can be restored without the others. | Established as a direction | Later; depends on where tenant data lives ([D-10](open-decisions.md)) |

## Engineering

| ID | Requirement | Standing | State |
|---|---|---|---|
| Q-ENG-1 | Design comes before implementation: an RFC is accepted before its work starts. | Established | Built as the process |
| Q-ENG-2 | Every change passes the gates, and continuous integration runs all of them. | Established | Built |
| Q-ENG-3 | Tests check what the design says, not what the code happens to do. | Established | Built: each design page lists its properties and their tests |
| Q-ENG-4 | Decisions of architecture are recorded with their reasons and alternatives. | Established | Built |
| Q-ENG-5 | A build can be repeated from pinned inputs. | Established | Built for the modules of the Workers: every input is pinned, and one commit gave the same modules, byte for byte, on a developer's machine and in continuous integration ([validation](../design/validation.md#measured)). The `wasm` gate prints their digests. Not compared: the tools that are built from source |
| Q-ENG-6 | Product code has no `unsafe` and does not panic. | Working assumption | Built |
| Q-ENG-7 | A schema that was released is never edited; it changes by a new migration. | Established | Applies from the first release |
| Q-ENG-8 | A test double behaves as the thing that it stands for: what a store must do is written once, and asked of the double and of the real thing. | Working assumption | Built for SQL and for the bucket, in the local runtime ([testing](../design/testing.md#the-contracts-of-the-ports)). Planned on the platform: *Evidence on the real platform* |
| Q-ENG-9 | A test or a check that guards a rule is shown to fail when the rule is broken. | Working assumption | Built for the checks of the `policy` gate, the comparison of tenants and the contracts of the ports, on every run; done by hand for the rest ([testing](../design/testing.md#checking-the-tests)) |

## Documentation

| ID | Requirement | Standing | State |
|---|---|---|---|
| Q-DOC-1 | The documentation serves three readers: those who are new, those who call the interfaces, and those who maintain the system. It lives in the repository and its links are checked. | Established | Built |
| Q-DOC-2 | At every release the documentation is compared with what was built. | Established | Built as a step of the release |
| Q-DOC-3 | What is not decided and what is not built is said, in the place where a reader would otherwise assume it. | Established | Built |
| Q-DOC-4 | The public interface and the format of an export are documented apart from the implementation. | Established | Partly: the public contract and the layout of the bucket. No export yet |
