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

## What does not change

What any use case takes or does. The sessions, the operator's proof and
`open_session` are as they are: they are unit 003-05. The operator is
not on the ports yet.

## Steps

1. Write the seal: it holds a reference to the store and names in its
   type the ports that made it. Its maker is public and takes the ports
   and the store; its opening is visible to this crate only.
2. Change the trait and both implementations.
3. Change every use. Nothing outside the module of the seal reads its
   field.
4. Write the six examples, and see each refused with the code of the
   RFC's table.
5. Apply the patch of the reading: it must no longer compile. Say with
   which error.

## Acceptance checks

1. The six examples are refused, each with its code.
2. `UseCaseKey` does not exist in the tree.
3. The reading's patch does not compile.
4. No test changed what it asserts. All eight gates hold.

## Evidence to hand in

The output of the step for the examples. The compiler's words for the
reading's patch. `git diff --stat`.

## When to stop and ask

- An attempt is refused with another code than the table names. The
  table is corrected then, not the example bent.
- An implementation needs to hand out a store that it does not own.
- The seal cannot be opened without something that is public.
