# teigdeig

[![CI](https://github.com/nabbisen/teigdeig/actions/workflows/ci.yml/badge.svg)](https://github.com/nabbisen/teigdeig/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
![Status: foundation, not for deployment](https://img.shields.io/badge/status-not_for_deployment-orange.svg)

**A content management system for many tenants at once — every tenant a
parcel of its own, shaped from one shared dough.**

## Overview

teigdeig lets many independent organisations manage, publish and deliver
their own content under their own domains, on one shared installation,
built for Cloudflare's developer platform in Rust.

The name joins two Norwegian words. A *teig* is a parcel of land: a piece
with a boundary and an owner. *Deig* is dough: one material that becomes
many different things. Every tenant is a parcel of its own, and every
parcel's content is shaped from the same shared foundation, then baked
into something distinct.

> **The project has made its first release, 0.1.0: the foundation.** It is
> a walking skeleton that runs on your own machine. It has a sign-in for
> development only and **must not be deployed**.

## Why, and when

Reach for teigdeig when one platform should serve many tenants and each of
them must really own its part:

- **A tenant is a boundary, not a label.** Its content, its members and
  its hostnames belong to it. The system is built so that crossing the
  boundary is hard to write, not only forbidden.
- **Publishing is baking.** A publication makes an immutable release,
  verifies it, and makes it the one that the site serves, in one step. The
  public never sees half of a change, a failed publication changes
  nothing, and going back to an earlier release is the same single step.
- **The public side cannot leak a draft.** The program that answers the
  public has no database and none of the studio's code.

It is not a website builder, not a host for a tenant's own programs, and
not a general database.

## Quick start

You need Rust (through `rustup`), Node.js 22.19 or newer, Python 3.11 or
newer, and a C compiler.

```sh
python3 tools/dev.py setup    # pinned tools, into this working copy only
python3 tools/dev.py demo     # both Workers, a tenant, one published entry
```

In a second terminal, read the demo tenant's site as anybody would:

```sh
curl -H "Host: demo.localhost" http://127.0.0.1:8787/content/v0/index.json
```

[The quick start](docs/src/guide/quick-start.md) goes on from there:
write as a member, publish, and take a release back.

## Design notes

- **Three planes, two Workers.** Control and authoring run in the `studio`
  Worker. Delivery runs in a Worker whose only binding is the bucket of
  published releases.
- **Access is a value.** A tenant's data can only be opened with a proof
  that the caller is a member, and only the authorization check can make
  one. Every SQL statement on tenant data binds the tenant.
- **Releases are immutable and addressed by their content.** One small
  pointer for each site says which release is served, and it is replaced
  only on the condition of its version.
- **Everything that decides anything is plain Rust without the platform**,
  tested natively, on the real SQL engine, with failures injected at
  every call. What the stores must do for that to mean something is
  written once and asked of both: the stand-ins of the tests, and the
  adapters of the Workers.
- **Eight gates, one command**: `python3 tools/gate.py`.

## More detail

The full documentation is an [mdBook](https://rust-lang.github.io/mdBook/)
in [`docs/`](docs/src/SUMMARY.md).

| To | Read |
|---|---|
| Understand what it is for | [The idea](docs/src/product/concept.md), [goals and non-goals](docs/src/product/goals.md) |
| Call it | [What the public gets](docs/src/reference/public-contract.md), [the studio's interface for development](docs/src/reference/development-api.md) |
| Understand how it works | [Architecture](docs/src/design/architecture.md), [tenancy](docs/src/design/tenancy.md), [publication](docs/src/design/publication.md), [security](docs/src/design/security.md) |
| Know why | [Decision records](docs/src/adr/index.md) |
| Know what is undecided | [Open decisions](docs/src/requirements/open-decisions.md) |
| Change it | [Development](docs/src/project/development.md), [how the project works](docs/src/project/process.md) |
| See what comes next | [Roadmap](ROADMAP.md), [RFCs](rfcs/README.md) |

## License

[Apache-2.0](LICENSE). See also [NOTICE](NOTICE).
