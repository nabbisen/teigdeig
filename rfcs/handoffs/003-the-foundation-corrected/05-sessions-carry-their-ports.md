# Unit 003-05 — A session carries its ports

**RFC.** [RFC 003](../../accepted/003-the-foundation-corrected.md), part
A, rules 2 to 5 and the table *What the compiler does not hold*;
acceptance criteria 1 to 4, 13 and 14;
[decision record 0020](../../../docs/src/adr/0020-proofs-bound-to-their-stores.md).
**Depends on.** 003-04 approved.

## Purpose

Today a session is a value by itself, good for any ports, and the
operator's proof is made by a function that anybody can call. After
this unit a session — a tenant's or the operator's — carries the ports
that it was opened on, a use case takes the session and nothing beside
it, and both are made in one module that a check pins.

## Read first

1. RFC 003: part A whole; risk 1, which names the obstacles that were
   found by reading; *Limits that remain*, 1.
2. Decision record 0020.
3. Every use case of `teigdeig-app`, for what it takes today.
4. `crates/api/src/sign_in.rs`, `handlers.rs`, `config.rs`.
5. The fixtures of the test kit, and the tests that keep a session or
   hand one back.
6. `tools/checks/proofs.py` and its cases.
7. `crates/app/src/access.rs`, which unit 003-04 wrote: the seal is
   there, and this unit completes the module.
8. RFC 003, part B, rule 2, as the review of unit 003-04 extended it;
   `tools/checks/placement.py`.

## What changes

- `teigdeig-app`: one module, `access`, with the seal, both sessions, and both
  makers — `open_session` and `open_operator` — and nothing else. Every
  use case of a tenant takes `&TenantSession<'_, P>`; every use case of
  the operator takes `&OperatorSession<'_, P>`; neither takes ports.
- The trait `Ports`: the principal that the configuration names as the
  operator, sealed. The configuration of the interface no longer holds
  it; both implementations of `Ports` do. It is read from the same
  variable as today, and stays what it is: a value of development.
- `teigdeig-api`: the sign-in and the handlers.
- The test kit, in every place that makes or keeps a session.
- The `policy` gate: the digest of the module; where `open_operator` and
  the finding of a principal may be named; that `open_session` and the
  tenants of a principal are each named once in the file of the
  handlers; cases for each, the first patch of finding 3 among them.
- The examples that must not compile: the two attempts on the
  operator's seal, and a session of each kind made from its parts. The
  example that exists for a tenant's session is replaced by these. The
  list of files that may implement a port gains the examples that have
  to.
- **Follow-up of unit 003-04**, in `tools/checks/placement.py`, its
  cases, and the rows `placement` of the pages *Testing* and
  *Development*: step 1. It comes first, in a commit of its own.
- The pages *Tenancy*, *Architecture*, *Security* and *Testing*: every
  sentence that says what the compiler holds says exactly that, and the
  five trusted places are named with what holds each. The note about
  the known gap is removed.

## What does not change

What any use case does, which permission it asks for, and any answer of
the interface. The functions `authorize` and `authorize_operator` of the
core stay as they are.

## Steps

Keep the trunk passing: the order below can be done as several commits.

**First, the follow-up of unit 003-04.**

1. **The word `test` stands in one place.** `placement` refuses a test
   in product code by four lists of forms, and the review of unit
   003-04 found two forms that are on none of them and that rustc
   1.101.0 takes: a `cfg` that `cfg_attr` hands over
   (`#[cfg_attr(test, cfg(false))]`, and with `not(test)`), and
   `cfg_select! { test => … }`. A list of forms is as complete as its
   last reading, so the rule is turned round (RFC 003, part B, rule 2):
   in a file of product code, the word `test` — as `rust.Code` reads
   words — stands over the declaration of a module, as
   `#[cfg(test)] mod name;`, and nowhere else. The tree has no other
   use of the word today. This replaces the lists of test attributes,
   of `cfg` that names `test`, of `cfg!` and of imports under another
   name, and what only they needed; the cases that are left are the
   forms of all four, the two new ones, and what must pass: the word
   inside a string, inside a comment and as part of a longer name, and
   every file of tests. `cfg_attr(test, …)` is no longer let through:
   nothing uses it, and the pages say so. If a rule of another kind
   needs one of the lists, keep that list and say which rule.

**Then the unit itself.**

2. The module, with the sessions beside the old ones if that helps.
3. The use cases of the operator, then those of a tenant, one module of
   use cases at a time, each with its callers.
4. The operator on the ports; the sign-in.
5. Remove what is left of the old sessions.
6. The checks of the gate. The rules that exist — where `authorize`
   and `authorize_operator` may be called — move in the same commit as
   the call that they allow, so that every commit passes the gate. The
   digest of the module and the new lists come last, when the module
   has its final text.
7. The native test of criterion 3: ports of the test's own making, with
   stores that say "owner" to everything; a session opened on them;
   every use case that the test can reach; then the real stores, which
   must be as they were.
8. The pages.

## Acceptance checks

1. No use case takes ports beside a session.
2. The examples are refused, each with its code.
3. The test of step 7 passes, and fails when a use case is given the
   real ports by hand.
4. Each new case of the `policy` gate fails as planted.
5. The test that walks every operation with every role passes unchanged
   in what it asserts.
6. All eight gates hold.
7. Each form of step 1 fails the `policy` gate, the two new ones among
   them; what must pass, passes; and the three scripts of unit 003-02
   find nothing unnoticed in what step 1 left.

## Evidence to hand in

The list of use cases with what each took and takes. The output for the
examples. The planted defects of the gate and of step 7. The list of
changed sentences. For step 1: the forms, with what the gate said of
each before and after.

## Round 2

The review of round 1 asked for two corrections. Each is a commit of
its own; nothing else of the unit changes.

1. **The configuration of the interface holds no operator.** The
   field of the sign-in goes. `ApiConfig::from_values` still refuses
   a value that is no principal, with the answer of today. The two
   assertions that read the field change as the question of round 1
   proposed: the first asks `config::operator` for the identifier;
   the second looks for it in the printed values. No other assertion
   changes.
2. **Who a request acts for carries its ports** (RFC 003, A.6). The
   fields of `Caller` are private to `sign_in.rs`, and it holds the
   ports that the sign-in asked. `dispatch` takes the caller and no
   ports: it opens a tenant's session, and lists a principal's
   tenants, on the ports of the caller. The lists of `proofs` stay as
   they are unless a name moves; if one does, its rule moves in the
   same commit. The digest of `access.rs` does not change. The row of
   the sign-in on the page *Security* says what the compiler now
   holds inside the crate.

**Acceptance checks of round 2**

1. `SignIn::Development` has no operator, and nothing of
   `teigdeig-api` reads `TEIGDEIG_OPERATOR` but `config::operator`.
2. A `Caller` that is written in another file of `teigdeig-api` does
   not compile: plant one in `lib.rs`, and hand in the compiler's
   words.
3. No function of the handlers takes ports.
4. No test changes what it asserts, but for the two of correction 1.
   All eight gates hold; the end-to-end checks are the 185 of today.

## When to stop and ask

- A use case needs two sessions at once, a session where it has none
  today, or a session that outlives the request that opened it.
- A fixture cannot be written without a value that is compared, printed
  or copied in a way that a session no longer allows.
- A test has to change what it asserts.
- Anything about who may act as whom is unclear. That is security: to
  the architect.
