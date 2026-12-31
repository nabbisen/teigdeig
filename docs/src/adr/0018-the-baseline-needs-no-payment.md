# 0018 — The baseline needs no payment

**Status.** Proposed

The direction is the owner's, given on 2026-12-31: the project is not to
take paid operation as its basis. The wording of the rules below and
their consequences are the architect's, and wait for the owner's word.

## Context

The architect had recommended an account on the provider's paid plan for
the first trials on the real platform, on the ground that the studio
needs it. The owner declined the premise and asked whether an account
with billing is needed at all. The ground did not hold: it rested on a
limit that does not apply, and on a number that nobody had measured
([the platform's plans](../design/platform-plans.md)).

Looked at part by part, the provider offers nearly everything that
teigdeig uses with an allowance that needs no payment and no method of
payment, and that stops at its limit. Two things are exceptions: the
object store, which the foundation chose for releases, and the hostnames
of customers, which are planned.

"Without payment" could mean three different things, and they must not be
mixed up:

1. *Nothing is paid*: usage stays within an allowance. But the account
   has a method of payment and is billed for what goes beyond.
2. *Nothing can be billed*: the account has no method of payment. At a
   limit, the service stops.
3. *Nothing is spent at all*, anywhere, also not for a domain.

The owner's words — not to operate on a billing basis — are read here as
the second. The first is not enough: an account that can be billed
without a limit is exactly a billing basis. The third is not reachable
for a product whose tenants have names of their own.

## Decision

1. **The baseline of teigdeig runs on an account that has no method of
   payment.** Everything that the product needs in order to work is in
   the baseline: both Workers, every store, a name for every tenant, the
   whole of publishing and reading.
2. **What cannot be had without payment is a capability, not a part of
   the product's working.** The product is complete without it; an
   operator turns it on, and the documentation says what it asks. As
   known today, the capabilities are: a tenant's own domain, and storage
   beyond the allowances.
3. **The design never relies on a limit being passed and billed.** At a
   limit of an allowance, teigdeig stops in a way that is decided and
   documented beforehand, and says so to whom it concerns
   ([Q-CST-5](../requirements/quality.md#cost)).
4. **Every limit of an allowance that the design depends on is a number
   in one place**, with its source and the day on which it was read, and
   the design has a stated margin to it.
5. **Paid operation stays possible.** Nothing is designed so that it
   works only without payment. An operator who pays gets higher limits,
   by configuration.
6. **Evidence is gathered on the baseline.** The trials on the real
   platform run on an account without a method of payment. A property
   that was only ever seen on a paid plan is not known to hold on the
   baseline.
7. **A statement that something needs payment is a claim like any
   other**: it has a source, a day, and the words of the source, on
   [the page of plans](../design/platform-plans.md).

## Alternatives

- **A paid plan with a limit on spending.** It is what the architect
  first recommended. The provider's limits on spending do not cover every
  product and "do not guarantee a maximum invoice amount". And it makes
  payment the condition for trying the product at all.
- **The object store within its allowance**, on an account with a method
  of payment. Nothing is paid as long as nothing goes wrong. It is
  reading 1 above, and it fails exactly when something does go wrong: a
  loop, or an attack, is billed.
- **No rule; decide part by part.** Then every part would be designed to
  the limits of whichever plan was at hand, and the sum would run on
  none.

## Consequences

- **Where a release is kept has to be decided again**
  ([0006](../adr/0006-releases-and-activation.md),
  [0007](../adr/0007-delivery-through-a-worker.md)). Those records chose
  the object store for good reasons, and its allowance is generous; but
  it is only had by subscription. What a release needs from its store is
  written as promises that any store can be held to, so this is a choice
  of an adapter. It is made by an RFC with measurements, in *Evidence on
  the real platform*.
- **A publication must fit 10 ms of processor time for a request, or be
  divided.** Dividing it is needed for large sites anyway. The bounds of
  0.1.0 — 200 entries, 8 MiB — were set with a paid plan in mind and
  will be set again from measurements.
- **Daily limits become something that the product has to speak about**:
  to a visitor of a site that has stopped for the day, and to a member.
- **The scale of the baseline is small**: at the traffic that the design
  assumes for a tenant, a few tens of tenants. That is the scale at which
  the project starts. Beyond it, an operator pays, and the cost is known
  because it was measured
  ([Q-CST-1](../requirements/quality.md#cost)).
- **A tenant's own domain is not in the baseline.** A name under the
  platform's domain is ([D-05](../requirements/open-decisions.md)).
- The arithmetic of [what a request costs](../design/delivery.md#what-a-request-costs)
  describes paid operation. It stays, as the cost of growing.

## Revisit when

- The provider changes what its allowances include, or what needs a
  method of payment.
- The owner decides that the first real tenants are served on a paid
  plan from the start: the baseline then remains what the project is
  developed and tried on.
