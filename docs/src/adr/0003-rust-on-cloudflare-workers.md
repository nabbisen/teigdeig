# 0003 — Rust, compiled to WebAssembly, on Cloudflare Workers

**Status.** Accepted

## Context

The platform is given: teigdeig runs on Cloudflare's developer platform
(Workers, R2, D1 and Cloudflare for SaaS). The language is the project's
choice. The realistic candidates on Workers are TypeScript, which is the
platform's first language, and Rust compiled to WebAssembly through the
`worker` crate.

What the choice has to serve:

- **Tenant isolation and release integrity are the product.** A mistake in
  them is the worst failure that the system can have. The more of them the
  compiler checks, the less depends on discipline.
- **Most of the system is not Cloudflare.** Identifiers, hostnames, content
  validation, the authorization table, the release format and the
  publication state machine are plain computation. They should be tested
  without a runtime.
- **The supply chain is part of the attack surface.**

Checked on 2026-12-31:

- `worker` 0.10.0 was released on 2026-12-25. It binds R2 (conditional
  writes, checksums, streamed bodies), D1 (prepared statements, atomic
  batches) and Durable Objects with their SQLite storage. Its minimum Rust
  version is 1.91.
- A Worker may be 64 MiB uncompressed; a Rust Worker of this kind is well
  under 1 MiB compressed. An isolate has 128 MB of memory on every plan,
  and must start within one second.
- Rust on Workers has no threads and no Tokio; futures are not `Send`.
- The crate's own documentation recommends testing a Rust Worker from
  outside, in the local runtime.

## Decision

1. The product is written in Rust, edition 2024, with the toolchain pinned
   in `rust-toolchain.toml`.
2. Workers are built with the `worker` crate and the `worker-build` tool,
   in the same version. `tools/versions.toml` names the version of every
   tool, and the `policy` gate keeps the tools at the versions of their
   crates.
3. Everything that is not a call to the platform lives in crates that do
   not depend on `worker` and are tested natively
   ([0013](0013-crates-and-their-direction.md)).
4. The workspace forbids `unsafe`, and outside tests it forbids `unwrap`,
   `expect`, `panic!`, `todo!`, `unimplemented!` and unchecked indexing.
   They are errors, not warnings. No lint is switched off in product code.
5. A dependency is added only when writing and owning the code would be
   worse. Every crate in the tree is checked by `cargo-deny`: licences,
   advisories, sources and duplicates.

## Alternatives

- **TypeScript.** The platform's first language: every feature arrives
  there first, examples are plentiful, and the local tools are built for
  it. It was not chosen because the properties that matter most here —
  that a value of one tenant cannot be passed where another tenant's is
  expected, that a state machine has no forgotten case, that an error is
  handled — are checked by the Rust compiler and only by convention in
  TypeScript, and because a TypeScript service of this kind brings a
  dependency tree that is an order of magnitude larger.
- **Rust for the core, TypeScript for the Workers.** Two languages, two
  toolchains and a boundary of generated bindings, to save a thin layer of
  glue. Not worth it.

## Consequences

- The compiler carries a large part of the tenant-isolation argument
  ([0010](0010-authorization.md), [0011](0011-identifiers.md)).
- The team needs Rust. Builds are slower than TypeScript's, and a heavy
  run on a shared machine goes through the guard
  ([0015](0015-gates-and-tools.md)).
- New features of the platform may reach `worker` late or not at all. A
  feature that the crate lacks is reached through `wasm-bindgen`, behind
  an adapter, or waited for. This is a real cost, and it is accepted.
- `worker` is at 0.x: an update can break the adapters. The adapters are
  thin and are the only code that it can break.
- Panics abort a Worker's isolate. Product code therefore has no panicking
  call, and the lints enforce it.

## Revisit when

- `worker` stops being maintained, or lags a platform feature that the
  roadmap needs by more than one milestone.
- The compressed size of a Worker passes 1 MiB, or its start time comes
  near the limit of one second.
