# 0007 — Public delivery goes through a Worker, which owns the hostname decision

**Status.** Accepted

## Context

Every tenant may bring its own hostname. A request arrives for
`www.example.org`, and something must decide which tenant's release
answers it, or that nobody's does. That decision is a security boundary.

The materials that the project started from hoped for a path on which
cached requests reach the object store without running a Worker, to save
the charge for requests, and asked for a proof of concept.

Checked on 2026-12-31, in Cloudflare's documentation:

- **Charges.** Workers Paid costs 5 USD a month and includes 10 million
  requests and 30 million CPU milliseconds; beyond that, 0.30 USD for a
  million requests and 0.02 USD for a million CPU milliseconds.
- **Workers Caching.** With `cache.enabled`, Cloudflare answers from a
  cache before the Worker runs. Such a request is charged as a request,
  without CPU time. Its cache is keyed "by the request path, entrypoint,
  `ctx.props`, and (by default) the Worker version, not by hostname".
- **Custom hostnames.** With Cloudflare for SaaS, a Worker on the route
  `*/*` of the provider's zone receives the requests of every custom
  hostname. Free, Pro and Business plans include 100 custom hostnames and
  charge 0.10 USD a month for each further one. Custom metadata for a
  hostname and proxying of apex domains are paid additions of the
  Enterprise plan.
- **R2 with a public domain.** A bucket is exposed as a whole, under
  domains of the account that owns it.

What follows from these facts:

- A bucket cannot be given to a customer's hostname with a prefix for
  each tenant: the domain must belong to our account, and the bucket is
  exposed as a whole. A rewrite from hostname to prefix before the bucket
  would need a rule for each hostname or the Enterprise additions.
- At the reference scale of 1,000 tenants with 100,000 requests each a
  month, the requests cost about 27 USD a month. The custom hostnames of
  the same tenants cost 90 USD. The charge for requests is not what
  decides the economics.
- What the Worker *reads* costs more than the request itself. R2 charges
  0.36 USD for a million reads, after 10 million free ones a month. A
  request that needs four reads — as the foundation's does — costs about
  140 USD a month at the same scale.
- Workers Caching on the entry point that receives the public request
  would answer `/index.json` of one tenant with the cached answer of
  another, because the hostname is not in its key.

## Decision

1. Every public request is answered by the `delivery` Worker. There is no
   public path to the bucket that does not pass it. The bucket has no
   public access.
2. The Worker decides the tenant from the hostname of the request, as the
   runtime reports it, through the registry's projection
   ([0012](0012-hostnames.md)). No header and no part of the path or the
   query chooses a tenant.
3. A hostname that the registry has not bound gets an answer that says
   nothing about any tenant.
4. **Workers Caching is not enabled on the entry point that receives the
   public request.** Any cache in front of or inside the Worker is used
   only with a key that we construct and that contains the tenant, the
   site and what identifies the content. The `policy` gate refuses a
   configuration of `delivery` that enables `cache`.
5. The answers carry what makes them safe to cache and to embed: a
   validator from the digest, an explicit `Cache-Control`, and the type
   from the manifest with `X-Content-Type-Options: nosniff`.

## Alternatives

- **The object store directly, without a Worker, for cached requests.**
  Not available for customers' hostnames on the plans in question, as
  shown above. It would also give up the hostname decision, the response
  headers and the ability to stop serving a suspended tenant.
- **Workers Caching in front of the public entry point.** Unsafe, as
  shown above.
- **A gateway entry point that resolves the tenant and calls a cached
  entry point with the tenant in `ctx.props`.** The documentation
  describes this pattern, and its key would then contain the tenant. It
  is a candidate for the caching RFC. It is not adopted now because it
  has not been run on custom hostnames, and because the `worker` crate's
  support for named entry points has not been examined.

## Consequences

- One place decides whose content a hostname shows, and it can be tested
  without the platform.
- Every public request is charged as a request. This is accepted, with
  the arithmetic above.
- Every public request costs some CPU time and four reads of the object
  store until a cache is designed. The reads are the larger part of the
  cost, and three of the four are the same for every path of a site:
  [the arithmetic](../design/delivery.md#what-a-request-costs). The design
  of that cache, and the delay after which a publication is seen
  everywhere, are the subject of a later RFC, with measurements.
- Apex domains (`example.org` without `www`) cannot be offered on the
  plans in question. This is recorded as
  [an open decision](../requirements/open-decisions.md).

## Revisit when

- The platform offers a documented, safe mapping from a custom hostname
  to a prefix of a bucket.
- Measured charges for requests become a material part of the cost of
  serving a tenant.
