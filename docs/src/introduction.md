# Introduction

**teigdeig** is a content management system for many tenants at once, built
for Cloudflare's developer platform. One installation serves many
organisations. Each of them owns its content, its people and its public
addresses, and none of them can see or disturb another.

The name joins two Norwegian words. A *teig* is a parcel of land: a piece
with a boundary and an owner. *Deig* is dough: one material that becomes
many different things. Every tenant is a parcel of its own, and every
parcel's content is shaped from the same shared foundation, then baked into
something distinct.

## Where the project is

The project has made its first release, **0.1.0, the foundation**. It is a
walking skeleton: one thin path through every layer, real at each step.

What works today, on your own machine:

- An operator creates tenants and binds hostnames to their sites.
- Members of a tenant write entries, in a role that says what they may do.
- A publication turns the entries that are marked ready into an immutable
  release, verifies it, and makes it the one that the site serves, in one
  step. An earlier release can be served again in the same way.
- The public reads the published documents from the tenant's hostname, and
  from nowhere else.

What does not exist yet: a real sign-in, a user interface, media, custom
content types, rendering of web pages, and everything that an operator
needs to run the service for others. [The roadmap](project/roadmap.md) says
in which order they come.

> **Version 0.1.0 must not be deployed.** It has a sign-in for development
> only, which proves nothing about who is calling. The configuration that is
> committed makes a deployment refuse every request, on purpose.

## How to read this book

- To see it run, go to [the quick start](guide/quick-start.md).
- To understand what it is for, read [the idea](product/concept.md) and
  [the goals and non-goals](product/goals.md).
- To call it, use the reference: [what the public
  gets](reference/public-contract.md) and [the studio's interface for
  development](reference/development-api.md).
- To change it, read [the architecture](design/architecture.md), then the
  design page of the part that you touch, then
  [development](project/development.md).
- To know why something is the way it is, look in [the decision
  records](adr/index.md). To know what is still undecided, look in [the open
  decisions](requirements/open-decisions.md).

Words that have a fixed meaning here — *tenant*, *site*, *release*,
*publication* and others — are in [the glossary](reference/glossary.md).
