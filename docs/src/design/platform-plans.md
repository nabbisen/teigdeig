# The platform's plans: what is free, and what needs payment

The owner's direction, of 2026-12-31: the project is not to rest on paid
operation. The question that came with it: **is an account with billing
needed?**

This page answers it part by part, from the provider's documentation as
it was read on 2026-12-31, with the words of the documentation where the
answer turns on them. It replaces a conclusion that the architect had
drawn too early: that the studio needs the provider's paid plan. What
follows for the design is proposed in [decision record
0018](../adr/0018-the-baseline-needs-no-payment.md).

Nothing here has been tried on an account. Prices and limits change;
every number is to be read again before it is relied on.

## The answer in short

| | |
|---|---|
| **The paid plan for Workers** | **Not needed** by anything that is known. The limit that was said to need it does not apply to the calls that the studio makes. One other limit, processor time, has not been measured |
| **A method of payment at the provider** | Needed today for **one** part of what is built: the store in which releases are kept. Usage within its allowance costs nothing, but the store is only had by a subscription, and what goes beyond the allowance is billed |
| **A method of payment, later** | Needed for one planned capability: **a tenant's own domain** |
| **Money that is not the provider's bill** | A domain for the platform. Without one, tenants cannot have names of their own |
| **Every other part listed below** | Has an allowance that needs neither payment nor a method of payment, and that **stops** at its limit instead of billing |

So: an account with billing is **not required by the idea** of teigdeig,
and it is **required by one choice** that the foundation made — where a
release is kept. That choice can be made again. It is the first thing
that *Evidence on the real platform* has to settle.

## Part by part

"Without payment" means: usable on an account that has no method of
payment.

| Part | Used for | Without payment? | The allowance | At the limit |
|---|---|---|---|---|
| **Workers**, free plan | Both Workers | **Yes.** "By default, users have access to the Workers Free plan" | 100,000 requests a day for the account; 10 ms of processor time for a request; 1,000 calls to the provider's own stores for a request | Requests fail with an error of the provider until midnight UTC, or pass the Worker by, as the route is set. A request over its processor time is ended |
| **D1** (SQL) | The registry; the data of tenants | **Yes** | 5 million rows read and 100,000 rows written a day; 5 GB in all; 500 MB for a database; 10 databases | "You will not be able to run queries against D1" until 00:00 UTC |
| **R2** (objects) | Releases: the pointer of a site, manifests, documents | **No.** "You need a Cloudflare account with an R2 subscription", which is added by a "checkout flow"; and "a primary payment method is required to purchase Cloudflare products and services" | 10 GB stored, 1 million writes and 10 million reads a month | **It is billed.** The provider's limits on spending cover Workers and Durable Objects, not R2, and "do not guarantee a maximum invoice amount" |
| **A tenant's own domain** (Cloudflare for SaaS) | Planned: *Hostnames and delivery* | **No.** To enable it on a plan that is not Enterprise: "Enter payment information" | 100 hostnames; each further one 0.10 USD a month | Billed for each hostname |
| **A zone**: the platform's own domain on the provider's free plan | A name for every tenant under the platform's domain; the studio's name | **Yes** at the provider. The domain itself is rented from a registrar, by the year | The provider's certificate covers the domain and one level of names under it | — |
| **`workers.dev`** | A name without any domain | **Yes** | One hostname for each Worker. The provider calls it "intended for personal or hobby projects that aren't business-critical" | — |
| **Durable Objects**, with SQLite | Not used. A candidate for the data of a tenant ([0008](../adr/0008-tenant-data-and-its-placement.md)) | **Yes** | 100,000 requests a day; 5 million rows read and 100,000 written a day; 5 GB in all | Objects "cannot start until the limits reset" |
| **KV** | Not used | **Yes** | 100,000 reads and 1,000 writes a day; 1 GB | Operations "fail with an error" |
| **Queues**, **Workflows** | Not used. Candidates for work that outlasts a request | **Yes** | Queues: 10,000 operations a day. Workflows: 3,000 steps a day, 10 ms of processor time for a step | — |
| **Continuous integration** on the host of the repository | The gates | **Yes**, for a public repository | — | — |

Sources: the provider's pages *Workers: Limits*, *Workers: Pricing*,
*D1: Limits*, *D1: Pricing*, *R2: Pricing*, *R2: Get started*, *Billing:
Create a billing profile*, *Billing: Usage-based billing*, *Cloudflare
for SaaS: Plans* and *Enable*, *Workers: workers.dev*, *Durable Objects:
Pricing*, *KV: Limits* and *Pricing*, *Queues: Pricing*, *Workflows:
Pricing* and *Limits*, *Universal SSL: Limitations*.

**What the documentation does not say.** That a subscription to R2 can be
had without a method of payment: the pages do not say so, and the
sentence about purchasing says the opposite in general. Whether the
owner's accounts already have such a subscription is not known to the
architect. It is a question for the owner, and it decides nothing about
the direction: an account with a subscription is an account that can be
billed.

## What the foundation asks of a free account

### Calls to the stores: they fit

The largest release that 0.1.0 allows needs about 420 calls to the stores
in one request ([publication](publication.md#the-work-is-bounded)). The
free plan allows a request 50 calls to addresses elsewhere and,
separately, 1,000 "subrequests to internal services"; D1 allows 1,000
queries for an invocation on the free plan. The studio calls nothing
elsewhere. **The earlier statement that this needs the paid plan was
wrong.**

### Processor time: not known

The free plan allows a request 10 ms of processor time. Waiting for a
store does not count. The provider says that "each isolate has some
built-in flexibility" for a Worker that "infrequently runs over", and
that a Worker which hits the limit "consistently" is ended. A design
cannot rest on that flexibility.

Nothing has measured the processor time of a request of teigdeig: the
local runtime neither enforces the limit nor reports the time. What can
be had locally is the time from sending a request to having its answer,
with the stores of the local runtime included — more than the processor
time of the Worker on that machine, and a machine that is not the
provider's. Measured once on the machine of the kickoff, on 2026-12-31:

| Request | Time, median |
|---|---|
| A public read: the index of 200 entries; one entry of 39 KB | 1.8 ms; 1.7 ms |
| The studio: the overview of a tenant; a list of 200 entries; saving a revision of 39 KB | 1.7 ms; 1.7 ms; 1.8 ms |
| A publication of 1 entry | 13 ms |
| A publication of 11 entries, 20 KB together | 19 ms |
| A publication of 51 entries, 0.4 MB together | 51 ms |
| A publication of 200 entries, 6.2 MB together | 215 ms |

What this allows to be said, and no more:

- **Ordinary requests have room.** Everything that a visitor or a member
  does, except publishing, took under 2 ms here with the stores included.
- **A large publication very likely does not fit.** It digests every
  document and writes it out, and its time grows with what is published.
- **Where the boundary lies is not known** — whether a site of ten
  entries publishes within the limit, or one of fifty.

The design already knows what a publication that is too large for one
request needs: to go on across requests. It has the parts for it — a
publication has states, every step can be repeated, and a request that is
sent again finishes what was begun. Sites larger than 200 entries need
the same thing. So the free plan does not ask for a different design; it
asks for this one sooner, and with a smaller step.

### The daily allowances

| Allowance | What it means for teigdeig |
|---|---|
| 100,000 requests a day, for both Workers together | Every public read is a request. At the 100,000 reads a month that the design assumes for a tenant, about 30 tenants. Whether a cache in front of the Worker changes this is not known: the provider says that a request answered from its cache does not run the Worker and is billed like one that does; whether it counts against this allowance is not said. To be tried |
| 5 million rows read, 100,000 rows written a day, for the account | Far more than the studio needs at that scale. A candidate that puts published releases into a database shares these rows with the studio: then public reads and authoring draw on one allowance |
| 10 databases; recovery of a state for 7 days; logs of 7 days | The design uses two databases. "A database for each tenant" is not possible without payment. The figures in [the record on tenant data](../adr/0008-tenant-data-and-its-placement.md) are those of a paid plan |
| 500 MB for a database | Enough for the registry. For the data of tenants it is a limit that is reached: [where tenant data lives](../adr/0008-tenant-data-and-its-placement.md) has to answer it |

**A free allowance stops; it does not bill.** That is what the owner's
direction asks for, and it has a price: on the day the allowance is used
up, the sites of all tenants stop until midnight UTC. A product that
runs on allowances has to know its limits, say them, and say what a
visitor sees at them. That is a requirement of its own
([Q-CST-5](../requirements/quality.md#cost)).

### Anybody can use the allowance up

100,000 requests a day are 1.16 requests a second. They are minutes of
work for one machine, and every request to any hostname of the platform
counts, also one that is answered "not found". On a paid plan such
requests cost money; on the baseline they cost every tenant the rest of
the day.

What the provider gives against this without payment, as read on
2026-12-31 in *WAF: Rate limiting rules*, *WAF: Custom rules*, *DDoS
protection* and *Workers: Rate limiting*:

| Protection | Without payment | What it does not do |
|---|---|---|
| Protection against floods (DDoS) | "Available on all plans" | It is made for floods. A sender at the pace of an eager reader is not one |
| Rate limiting in the firewall | One rule; it counts by address, over 10 seconds, and blocks for 10 seconds | A sender that stays under the rule, or that has several addresses, passes. Whether a refused request counts against the allowance is not said |
| Custom rules in the firewall | Five | They refuse what can be described beforehand |
| A rate limit inside the Worker | Yes; "approximate", and counted apart at each of the provider's locations | It runs in the Worker: the request has been counted already |

**So the baseline has no defence of its availability against somebody
who means to stop it.** One address held to an ordinary pace can use
most of a day's allowance; several can use all of it. The protections
above make it less easy and catch accidents — a loop, a crawler. They do
not close it. This is stated as a property of the baseline
([0018](../adr/0018-the-baseline-needs-no-payment.md), rule 3), not left
for somebody to find out. An installation that must stay up against such
a sender is on a paid plan, where the same requests cost money instead.

## Where a release can be kept

A release is kept in a bucket because a bucket gives what activation
needs: a write that sees the write before it, a write on condition, a
checksum that the store verifies, and objects of any size
([0006](../adr/0006-releases-and-activation.md)). What the design asks of
that store is written down as 19 promises, and the adapters are held to
them ([testing](testing.md#the-contracts-of-the-ports)). So the question
"what else could keep a release" has a precise form: **which store
without payment keeps the 19 promises?**

| Candidate | For it | Against it | To be found out |
|---|---|---|---|
| **R2, with a subscription** and the intention to stay within the allowance | Nothing changes | It is an account that can be billed, without a limit. It is what the owner's direction is about | — |
| **A D1 database of its own**, holding nothing but published releases, as the only thing that the public Worker has | Without payment. A write on condition is one statement. The public Worker still cannot reach a draft: the boundary is which database it has, as today it is which bucket | It breaks the letter of [0005](../adr/0005-planes-and-workers.md): the public Worker gets a database. It is another database than the one that records a publication, so activation and its record are still two steps. The store does not check a digest: the Worker has to, on its 10 ms, and no longer independently of the writer. The day's rows are shared with the studio. A database answers one query at a time, for the reads of all tenants. A row holds at most 2 MB, a database 500 MB without payment, and it is the third of ten. One database is in one place: a read from far away is slower | The time of a public read from several regions; what replication of reads gives and asks; how releases of many tenants fit |
| **A Durable Object for each tenant**, with its own SQLite | Without payment. The strongest separation between tenants, and the answer that the record on tenant data expects anyway | An object lives in one place. Every public read wakes one. 100,000 requests a day to all objects together, and 13,000 GB-seconds of running a day; past either, "requests that need to start an object fail, even if they do not access storage". It checks no digest either. A row holds at most 8 MB | The same, and what a sleeping object costs a first visitor |
| **KV** for the documents, with the pointer elsewhere | Without payment; read fast everywhere | 1,000 writes a day without payment: five publications of the largest release. No write on condition. A read may see an old state | — |

The architect expects the second or the third, and expects the choice to
depend on the decision about where tenant data lives. It is not decided
here: it needs the probe to be run against each candidate on a real
account, and measurements. Whatever is chosen, **files of media are
another matter**: they are large, and the stores without payment are
small.

The ports keep this out of the core, the use cases and the delivery
path: none of them knows what R2 is. It is still more than a change of
an adapter. Of the 19 promises, the candidates cannot keep one as it
stands — "the store verifies the digest" — and
[delivery](delivery.md) rests on that check being made by somebody else
than the writer. And one candidate changes which stores the public
Worker has. The RFC that chooses has to answer both.

## Names

| A tenant is reached at | Needs | Without payment? |
|---|---|---|
| A name under the platform's domain: `bakery.example.net` | A domain on the account, registered elsewhere, so that the account keeps no method of payment; one route for all names under it | Yes at the provider. The domain is rented |
| A name under the tenant's own domain: `www.bakery.example` | The provider's product for the hostnames of customers | No: payment information, then 100 hostnames without charge |
| The tenant's domain itself: `bakery.example` | The same. The provider's way of serving it directly is on its plan for enterprises; whether it works where the tenant's own name service can point the bare domain elsewhere has not been tried | No |
| A path under one shared name | Nothing | Yes. But a path is not a name of one's own, and the design decides the tenant by the hostname on purpose ([0012](../adr/0012-hostnames.md)) |

The first is the baseline. The second is a capability that an operator
turns on, knowing what it asks.

**Names under one domain are neighbours to a browser.** The sites of all
tenants and the studio are then "the same site": a cookie that is only
kept from "other sites" is not kept from a tenant's page. The studio's
protection must therefore rest on the exact origin and never on the
site ([RFC 002](https://github.com/nabbisen/teigdeig/blob/main/rfcs/accepted/002-the-studios-first-pages.md);
[security](security.md)). Whether the studio should live under another
domain than the tenants is a question for *Hostnames and delivery*.

## What stays open

1. The processor time of every kind of request, on the platform.
2. Where a release is kept without payment.
3. What a visitor and a member see at each daily limit.
4. Whether a request that the firewall refuses, or that the cache
   answers, counts against the day's requests.
5. Whether the owner's accounts have a domain, and a subscription to the
   object store.
6. Whether the provider's terms allow serving other people's sites on
   the free plan. Not a trial: the terms have to be read.

The first five belong to *Evidence on the real platform* in [the
roadmap](../project/roadmap.md).
