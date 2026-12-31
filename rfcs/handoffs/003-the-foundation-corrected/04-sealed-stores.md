# Unit 003-04 — The stores come out of the ports sealed

**RFC.** [RFC 003](../../accepted/003-the-foundation-corrected.md), part
A, rule 1, and acceptance criteria 1, 13 and 14;
[decision record 0020](../../../docs/src/adr/0020-proofs-bound-to-their-stores.md),
rule 2.
**Depends on.** 003-03 approved.

## Purpose

Today the ports open a store against a key, and hand that key to
whatever implements them. After this unit no key exists: a store comes
out of the ports sealed, only the crate of the use cases opens the
seal, and what one implementation sealed cannot be handed out by
another. What a use case takes does not change yet.

## Read first

1. RFC 003: findings 1 and 2; part A whole, with both tables; risk 4.
2. Decision record 0020, and the records 0010 and 0013 that it changes.
3. `crates/app/src/ports.rs` whole; every place that calls `registry`,
   `tenant_database` or `published`.
4. The two implementations of `Ports`: the world of the test kit and
   the `Platform` of the studio Worker.
5. The patch of the reading that reached the stores.

## What changes

- `teigdeig-app`: the seal, in the module that unit 003-05 will complete;
  the trait `Ports`; every use of a store, which opens the seal through
  one function of that module. `UseCaseKey` is removed.
- Both implementations of `Ports`.
- The examples that must not compile: the one about the key is replaced
  by two attempts for each of the three stores — to open a seal, and to
  hand out the seal of other ports as one's own.
- `tools/checks`: the list of files that may implement a port gains
  the examples that have to.
- The pages *Tenancy*, *Testing* and *Development* where they speak of
  the key.
- **Follow-ups of unit 003-03**, in `tools/runtime.py`, `tools/e2e.py`
  and `tools/checks`: steps 1 and 2. They come first, in a commit of
  their own.

## What does not change

What any use case takes or does. The sessions, the operator's proof and
`open_session` are as they are: they are unit 003-05. The operator is
not on the ports yet.

## Steps

**First, the follow-ups of unit 003-03.**

1. **The tool of the end-to-end gate takes an early answer as an
   answer.** The gate failed once in eleven runs with a broken pipe,
   while the tool was sending a body that the studio refuses without
   reading it. The studio is right: it reads no body that it is not
   going to use. The tool is wrong to depend on having sent everything
   before the answer comes. First make the failure happen on purpose,
   and say how; then change the tool so that both requests with a body
   that is too large show their answers — 413 and 401 — whoever is
   faster; then show it with the failure still forced, many times in a
   row. If the answer itself can be lost when the runtime closes, say
   so: that is a finding about the runtime, and a question.
2. **A test in product code, under any name.** `placement` says that in
   a file of product code `cfg` names `test` in one place only, and
   that a test attribute stands in none. Two forms pass: the attribute
   brought in under another name (`use …::test as check;`), and
   `cfg!(test)`. Refuse both, each with its case, so that the sentence
   is true as it stands. `cfg_attr(test, …)` with anything else stays
   as it is, and the page says so.

**Then the unit itself.**

3. Write the seal: it holds a reference to the store and names in its
   type the ports that made it. Its maker is public and takes the ports
   and the store; its opening is visible to this crate only.
4. Change the trait and both implementations.
5. Change every use. Nothing outside the module of the seal reads its
   field.
6. Write the six examples, and see each refused with the code of the
   RFC's table.
7. Apply the patch of the reading: it must no longer compile. Say with
   which error.

## Acceptance checks

1. The six examples are refused, each with its code.
2. `UseCaseKey` does not exist in the tree.
3. The reading's patch does not compile.
4. No test changed what it asserts. All eight gates hold.
5. With the failure of step 1 forced, the end-to-end gate holds every
   time of many; each form of step 2 fails the `policy` gate.

## Evidence to hand in

The output of the step for the examples. The compiler's words for the
reading's patch. `git diff --stat`. For step 1: how the failure was
forced, the failing run before the change, and the runs after it.

## When to stop and ask

- An attempt is refused with another code than the table names. The
  table is corrected then, not the example bent.
- An implementation needs to hand out a store that it does not own.
- The seal cannot be opened without something that is public.
