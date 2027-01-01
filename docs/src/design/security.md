# Security and the threat model

This page says what teigdeig protects, from whom, by which mechanism, and
— with equal weight — what it does not protect yet. It is updated with
every release.

> **0.1.0 must not be deployed.** It has no real sign-in. The rest of this
> page describes a foundation, not a service that is ready for the
> internet.

## What is protected

| Asset | Why it matters |
|---|---|
| A tenant's unpublished content | It is private until the tenant publishes it |
| A tenant's published site | Its integrity is the tenant's public face |
| The link between a hostname and a site | Whoever controls it controls what a domain shows |
| Memberships and roles | They are the tenant's control over itself |
| The platform's bill, or its allowance | On a paid plan every request and every read is paid for. On the baseline without payment ([0018](../adr/0018-the-baseline-needs-no-payment.md)) nothing is billed, and the allowance of a day can be used up by anybody: then every site stops until midnight UTC |

## Who is not trusted

| Actor | Can do | Must not be able to |
|---|---|---|
| Anybody on the internet | Send any request to any hostname | Read anything unpublished, change anything, learn which tenants exist |
| A member of a tenant | What their role allows, in their tenant | Anything in another tenant; anything beyond their role |
| A tenant as a whole | Publish any content of the kinds that the platform offers | Affect another tenant's site, data or hostnames |
| An operator | Create tenants, bind hostnames | Read or change a tenant's content |
| A dependency | Run inside the Workers or the build | Be replaced silently by another version |

Content is hostile input too: what one tenant writes is delivered to
readers on that tenant's hostname, and must not be able to reach beyond
it.

## The boundaries

```text
   internet ──► delivery Worker ──► bucket (read)                [public]
   ─────────────────────────────────────────────────────────────────────
   internet ──► studio Worker ──► sign-in ──► membership ──► permission
                                   │
                                   ├──► registry
                                   ├──► tenant data
                                   └──► bucket (write)           [private]
```

Two boundaries carry most of the weight:

- **Between public and private.** The `delivery` Worker has one binding,
  the bucket, and none of the studio's code. It cannot read a draft,
  because nothing that it can reach contains one.
- **Between tenants.** A tenant's data is opened only with a proof that
  the caller is a member, and every statement and every object key carries
  the tenant ([tenancy](tenancy.md)).

## What the compiler holds, and what is trusted

A store comes out of the ports sealed, and a session, a tenant's or the
operator's, carries the ports that it was opened on. Against every crate
but `teigdeig-app`, which holds the use cases, the compiler holds that:

- what the ports sealed — the registry, the data of tenants, the bucket,
  who the operator is — cannot be opened;
- what other ports sealed cannot be handed out as one's own;
- a session cannot be made from its parts;
- nor can a statement, so that no SQL but the catalogue's passes the port
  of a database.

So ports of somebody's own making give a session that reaches their own
stores and no others ([0020](../adr/0020-proofs-bound-to-their-stores.md)).

Types do not hold the rest. Five places are trusted, and something holds
each of them:

| Place | Why it is trusted | What holds it |
|---|---|---|
| `teigdeig-app` | It is where a use case is written, and where a seal is opened | Review; the test that walks every operation with every role; the `policy` gate holds the digest of the one module that makes sessions, so that a change of it is a change of the check too |
| The sign-in of `teigdeig-api` | It says whom a request acts for. Whoever can name a principal can open that principal's session, and the identifier of a principal is no secret | Review; the compiler, inside that crate: only the file of the sign-in makes the value that says whom a request acts for, and that value opens a tenant's session and lists the tenants for the principal that it names, on the ports that were asked, so the handlers hold no ports; the `policy` gate: what opens the operator's session, what finds a principal, what opens a tenant's session and what lists a principal's tenants are each named once in the file of the sign-in, and nowhere else in the product |
| What implements a store or the ports | It owns the stores: the adapters, the studio Worker's `Platform`, the stand-ins and one test of the test kit, and the examples that must not compile | Review; the `policy` gate: the three are implemented in the files that are listed and nowhere else |
| The entry of a Worker | It owns the bindings of the platform | Review; the configuration, which binds nothing else; the `policy` gate: a Worker names a binding only where and as often as is listed, and has one configuration file |
| The lints of the workspace | `unsafe` would undo all of the above | The `policy` gate: the workspace forbids it, and every crate takes the lints of the workspace |

The checks of the `policy` gate search for names. They are a net behind
these places and no proof of them ([testing](testing.md#static-checks)).

## Threats, and what answers them

"Built" means: in the code of 0.1.0, with a test that fails without it.

| Threat | Built in 0.1.0 | Not yet |
|---|---|---|
| **A member reads or changes another tenant's data** | Proof of access as a type, made in one module from one statement, and good only for the stores that were asked; statements that only the catalogue can make, each with the tenant bound; keys that include the tenant; the isolation scenarios, and the comparison of a tenant alone with the same tenant among others | Real sign-in, without which a "member" is whoever holds the development key |
| **A member does more than their role allows** | The permission is asked where a request arrives and again where the data is opened; a test walks every operation with every role | Roles are provisional: the set of roles is [an open decision](../requirements/open-decisions.md) |
| **A stranger finds out which tenants exist** | One answer, byte for byte and statement for statement, for a tenant that is not yours and a tenant that does not exist; one answer for every public "not found" | The time of an answer was not measured |
| **A caller learns about a request that they may not make** | The order of the checks: the address, the sign-in, the membership and the permission come before the query, the headers and the body, and the body is not read before them | — |
| **The public path leaks a draft** | A Worker without a database; a gate that checks its bindings, its dependencies and the text of its module | — |
| **Something private is put into a public document** | A document is built from the validated fields and the names of the entry, and from nothing else: the builder is never given an author, a member or a revision number | A review of every new kind of document |
| **A request claims another hostname** | The hostname comes from the runtime; no header that claims one is read; one canonical spelling | Confirmation of the behaviour on the real platform |
| **A hostname is taken over** | The registry's key decides who holds a name; only an operator binds; reserved names; nothing is ever rebound | Proof that a tenant controls a domain; the state of certificates; removal that is safe against delayed writers |
| **One tenant's page is served for another from a cache** | No cache: the platform's cache is off and a gate keeps it off; documents `no-cache`, everything else `no-store` | A cache whose keys contain the tenant |
| **A publication is seen half done, or damaged** | Immutable releases; verification before activation; one conditional write; the manifest hashed on every request, and every document compared with the size and the checksum that the store recorded, before it is served; a publication can fail only before the pointer is touched, so "failed" never describes a site that changed | Repair of a damaged object |
| **A delayed writer brings an old release back** | The pointer's version and generation; the order of activation | — |
| **Content attacks its readers** | The only public type is JSON, from a fixed list; `nosniff`; a content security policy that allows nothing; one rule for all stored text, which refuses control characters and every line break but the line feed, and repairs nothing | Rules for HTML and for media before either exists. Characters that change the direction of text or cannot be seen are still accepted: whether to refuse them is an open question for the studio's pages, which will show such text to people |
| **Injection into SQL** | Every statement is static text with bound parameters, in one catalogue | — |
| **Oversized or malformed requests** | A length is required and limited to 1 MiB before a body is read; a body is read only after the caller is authorized; strict parsers that refuse what they do not know | Limits on the rate of requests |
| **One request is made to do unbounded work** | Every statement returns a bounded number of rows; a list has at most 200 items and says when it was cut; a publication is measured before its content is read, and has at most 201 documents and 8 MiB; the bucket adapters read no object of more than 1 MiB whole | Limits by plan; the time of the largest publication on the real platform |
| **Forged requests from a browser (CSRF)** | Does not apply: the development sign-in is a header that a browser never sends by itself, and there are no cookies | Protection as soon as there are sessions in cookies |
| **Requests that the server makes for an attacker (SSRF)** | Does not apply: the Workers call their bindings and nothing else | Rules before the first webhook or import |
| **Somebody runs up the bill** | Only the bounds on one request, above. Nothing limits how many requests are made | Rate limits, quotas for each tenant, alarms; a cache — see [what a request costs](delivery.md#what-a-request-costs) |
| **An operator, or a stolen operator account, reads content** | Operators have no permission on content and are not members | An audit log; support access that is limited in time and recorded |
| **Details of a failure leak** | Problems name a kind and never quote a store's error; the details go to the log. Neither Worker leaves an answer to the runtime, whose answer to an error would carry the error's text: whatever fails once a Worker runs, the answer is one of the Worker's own. Some malformed requests never reach a Worker — two `Host` headers, a length that is no number — and the runtime answers them itself, without a problem document: seen in the local runtime, not known of the platform. The key of the sign-in does not print itself, as part of a request or of the configuration | A policy for what logs may contain, and for how long |
| **Identifiers collide, or a time is wrong** | Nothing rests on an identifier being unknown: an identifier names a thing and never opens it. A second identifier that equals a first is refused by the key of its table. The studio tries the clock and the random generator when a request begins, and without them answers every request with 503. A runtime without a clock cannot be had in a test: of this, only the answer is tested | — |
| **Code that exists for tests is reachable where tenants are** | The probe is a Worker of its own with stores of its own, answers only where the environment calls itself `development`, and is never deployed; the door that damages the bucket exists only inside the tool that starts the local runtime for the tests. The `policy` gate refuses a product crate that depends on anything made for tests, and a probe that names a store of the product | — |
| **A dependency is replaced or compromised** | See below | Notices of third-party licences; signed releases |
| **A secret leaks** | The one secret, the development key, is kept only as a digest and is never logged; the public Worker has no secret; a gate scans what is committed | Management of real secrets |
| **Data is lost** | Nothing is ever deleted or overwritten | Backups, restore drills, export |

## What the evidence rests on

Most of the claims above are proved by tests that run natively, on a real
SQL engine and on a stand-in for the bucket. They are claims about the
Workers only as far as the adapters to D1 and R2 behave as those stand-ins
do. That is itself checked: what the ports promise is written once and
asked of both sides, of the adapters in the local runtime
([testing](testing.md#the-contracts-of-the-ports)).

Two limits remain, and are stated wherever they matter:

- **The local runtime is not the platform.** Nothing on this page has been
  shown on a real account yet ([validation](validation.md)).
- **Two writes at the very same moment** were not produced. The tests show
  every order of two requests; that the stores refuse one of two writes
  that truly overlap is the platform's promise.

## The development sign-in is not security

In 0.1.0 a request signs in by showing a shared key and naming the
principal that it acts for. **Whoever holds the key can be anybody.** It
exists so that everything behind authentication — membership, permissions,
isolation — is real code that can be tested, before real authentication is
built ([0014](../adr/0014-development-sign-in.md)).

What keeps it from becoming an accident:

- It works only when the environment calls itself `development` and the
  key has at least 32 characters. In every other case the studio refuses
  every request.
- The configuration in the repository declares no environment and no key.
  A Worker deployed from it answers 503 to everything.
- Without the key, a caller learns nothing: not whether an address exists,
  not whether a principal does.
- The key is compared through digests, by code that is written to take a
  time that does not depend on where two values differ. No test shows
  that.

## The supply chain

| Measure | How |
|---|---|
| Exact versions | `Cargo.lock` and `package-lock.json` are committed; every command runs `--locked` or `npm ci` |
| Known vulnerabilities and licences | The `deny` gate: advisories, licences from an allowed list, no wildcard versions, crates from crates.io only |
| No code runs at install | `ignore-scripts=true` for npm |
| **The build downloads nothing** | The tool that packages a Worker would fetch `wasm-bindgen` and an optimizer as binaries, without checking a digest. The build points it to a `wasm-bindgen` that was built from source in the pinned version, and leaves the optimizer out |
| Tools at the versions of their crates | One file of versions; the `policy` gate compares it with the lock file |
| A built module says nothing about who built it | The release profile keeps the folders of the building machine out of what is built; the `wasm` gate fails for a module that names one, and prints a digest so that two builds of one commit can be compared |
| Few dependencies | The domain depends on `serde`, `serde_json` and `sha2`. The Workers add `worker`. The Node package has one dependency, for development: the local runtime |
| Actions pinned | The CI workflow names actions by commit, and has read-only permission |

One advisory is accepted, with its reason in `deny.toml`: `chrono`, which
the `worker` crate brings in, is reported as unmaintained. teigdeig does
not call it.

## Before anything is deployed

What must exist before a real tenant, as far as it is security, in the
order of [the roadmap](../project/roadmap.md). The whole list — with
export, the laws, the provider's terms and the audit of accessibility —
is in the roadmap, under *Thresholds*, and that one counts:

1. Real sign-in and sessions, with protection against forged requests.
2. An audit log of every change of access and every publication.
3. Limits: on the rate of requests, on what a tenant may use.
4. Proof of control of a domain, and a safe way to remove a binding.
5. Backups, and a restore that was rehearsed.
6. The behaviour of the real platform confirmed
   ([validation](validation.md)).
7. A review of security by somebody who did not build it, and a test of
   penetration.

## Reviews so far

| What | By whom | Result |
|---|---|---|
| The code of the foundation, before 0.1.0, against the claims of the design | Two automated readers that had not written it: one for the isolation of tenants, authorization and the interface; one for publication, delivery and the adapters to the platform. The architect for the tools and the tests | Every finding was mended or is listed on this page and in the limits of the design pages. Each mended finding has a test that fails without the fix; the tests that had missed a planted defect were rebuilt ([testing](testing.md#checking-the-tests)). The principal findings are in the evidence of RFC 001 |

This is not the review of item 7 above. Nobody outside the project, and
nobody who has to build on the foundation, has looked at it yet.

## Reporting a vulnerability

See `SECURITY.md` in the repository.
