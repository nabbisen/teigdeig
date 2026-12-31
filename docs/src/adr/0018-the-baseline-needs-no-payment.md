# 0018 — The baseline needs no payment

**Status.** Accepted

The direction is the owner's, given on 2026-12-31: the project is not to
take paid operation as its basis. The wording of the rules is the
architect's. The owner authorized the record on the same day and asked
that it be verified once more before it was recorded. That reading — by
somebody who had not written it, against the provider's documentation —
confirmed the facts that the record rests on and found that it promised
more than the baseline can keep, in four places. They are corrected
here: what the baseline is and what it does **not** promise (rules 1 and
3), which trials cannot run on it (rule 7), and which earlier decisions
it reopens.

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

1. **The baseline is the configuration of teigdeig on an account that
   has no method of payment.** Every function of the product works on
   it: both Workers, every store, a name for every tenant, the whole of
   publishing and reading. It is what the project is developed on, tried
   on and shown on.
2. **Whether real tenants are served on the baseline is a choice of
   whoever runs an installation**, made knowing rule 3. For the project's
   own installation it is the owner's choice, at the threshold of the
   first real tenant.
3. **What the baseline does not promise is stated, and is not hidden
   behind the word "free".**
   - *Availability against somebody who means harm.* An allowance of a
     day can be used up by one sender in minutes, and then every site
     stops until the allowance returns. The provider's free protections
     narrow this and do not close it
     ([the page of plans](../design/platform-plans.md#anybody-can-use-the-allowance-up)).
   - *Scale.* The allowances are shared by all tenants and by both
     Workers.
   - *A tenant's own domain.*
   - *Recovery further back than the provider keeps without payment.*
   - *Media*, until its own milestone says where large files can live
     without payment, or says that they are a capability.
4. **What cannot be had without payment is a capability.** An operator
   turns it on, and the documentation says what it asks of the account.
   As known today: a tenant's own domain; storage, traffic and recovery
   beyond the allowances; and with them a defence of availability.
5. **The design never relies on a limit being passed and billed.** At a
   limit of an allowance, teigdeig stops in a way that is decided and
   documented beforehand, and says so to whom it concerns
   ([Q-CST-5](../requirements/quality.md#cost)).
6. **Every limit of an allowance that the design depends on is listed on
   one page**, [the page of plans](../design/platform-plans.md), with its
   source and the day on which it was read; other pages point there. The
   design has a stated margin to each.
7. **Evidence is gathered on the baseline, and what cannot be tried
   there is said to be untried.** The trials on the real platform run on
   an account without a method of payment. A property that was only ever
   seen on a paid plan is not known to hold on the baseline. A belief
   about something that needs payment — the object store, a tenant's own
   domain, a price as billed — stays "not validated", by name, until the
   owner allows a trial of it.
8. **Paid operation stays possible.** Nothing is designed so that it
   works only without payment. Moving an installation to a paid plan is
   a deployment with another configuration, and where a store changes, a
   migration of what it holds.
9. **A statement that something needs payment is a claim like any
   other**: it has a source, a day, and the words of the source, on the
   page of plans.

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

- **Where a published release is kept has to be decided again**
  ([0006](../adr/0006-releases-and-activation.md),
  [0007](../adr/0007-delivery-through-a-worker.md)). Those records chose
  the object store for good reasons, and its allowance is generous; but
  it is only had by subscription. What a release needs from its store is
  written as promises that any store can be held to. The choice is made
  by an RFC with measurements, in *Evidence on the real platform*.
- **Two rules of [0005](0005-planes-and-workers.md) are touched, and
  that RFC has to answer both.** "The public Worker has no binding to
  any database": one candidate is a database that holds nothing but
  published releases. The purpose of the rule — the public side cannot
  reach anything unpublished — can be kept; its letter cannot. And
  "public traffic cannot slow authoring down, whatever its volume": on
  the baseline both Workers draw on the same allowances of a day.
- **The figures of [0008](0008-tenant-data-and-its-placement.md) are
  those of a paid plan.** Without payment a database holds 500 MB, an
  account has ten, and a state can be recovered for seven days. "A
  database for each tenant" is therefore not a placement of the
  baseline.
- **Something that the object store does for teigdeig must be done
  elsewhere**: it checks the digest of what is written. Another store
  does not, and the check then costs processor time of the Worker.
- **A publication must fit 10 ms of processor time for a request, or be
  divided.** Dividing it is needed for large sites anyway. The bounds of
  0.1.0 — 200 entries, 8 MiB — were set with a paid plan in mind and
  will be set again from measurements.
- **Daily limits become something that the product has to speak about**:
  to a visitor of a site that has stopped for the day, and to a member.
- **The scale of the baseline is small.** 100,000 requests a day, shared
  by everything, are 30 tenants at the traffic that the design assumes
  for one — with no margin, and before counting the studio and the
  requests that are answered "not found". With the margin that rule 6
  asks for it is fewer. Beyond it an operator pays; what that costs is
  known as arithmetic from list prices, not from a bill
  ([Q-CST-1](../requirements/quality.md#cost)).
- **A tenant's own domain is not in the baseline.** A name under the
  platform's domain is ([D-05](../requirements/open-decisions.md)). The
  platform's domain is registered somewhere else than on the account, so
  that the account stays without a method of payment.
- The arithmetic of [what a request costs](../design/delivery.md#what-a-request-costs)
  describes paid operation. It stays, as the cost of growing.

## Not known

- Whether the provider's terms allow serving other people's sites on
  its free plan. Its documentation calls parts of the free offer a way
  "to prototype and experiment"; the terms themselves have not been
  read. It has to be, before a real tenant is served on the baseline.
- Whether a request that the provider's firewall refuses, or that its
  cache answers, counts against the allowance of a day.

## Revisit when

- The provider changes what its allowances include, or what needs a
  method of payment.
- One of the two things above turns out against the baseline.
