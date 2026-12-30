# 0012 — One spelling for a hostname; the registry alone says whose it is

**Status.** Accepted

## Context

A hostname chooses the tenant whose content the public sees
([0007](0007-delivery-through-a-worker.md)). Two spellings of one hostname
that are treated as two hostnames, or one hostname that two tenants can
both claim, would be a way to show the wrong tenant's content.

Hostnames arrive in many spellings: upper case, a trailing dot, a port, an
internationalised name in Unicode or in its ASCII form.

## Decision

1. **A hostname has one canonical spelling**, and only that spelling is
   stored, compared and used in a key: lower case ASCII; labels of
   letters, digits and hyphens, 1 to 63 characters, no hyphen at either
   end; at least two labels; at most 253 characters; a last label that is
   not all digits; no trailing dot; no port.
2. **Input is brought to that spelling or refused.** Upper case is
   lowered and one trailing dot is removed. Anything else that does not
   fit is refused; nothing is repaired by guessing. That is for the
   hostname of a request, which a browser writes. **Where somebody names
   a hostname in order to bind it, only the canonical spelling is taken**,
   and the refusal says how the name must be written: nobody is left
   believing that the spelling they sent is the one that was stored.
3. **Internationalised names are accepted in their ASCII form only**
   (`xn--…`), and are treated as the letters they are. Input in Unicode
   is refused, with a message that says so. Converting between the forms
   is done in the interface, when the project decides the rules that it
   follows.
4. **No wildcards and no addresses.** `*.example.org`, IPv4 and IPv6
   literals are refused.
5. **A hostname belongs to at most one site.** The registry enforces it
   with a key. Whoever binds first holds the name until it is released.
6. **The registry is the only authority.** The `delivery` Worker reads a
   copy of the binding from the bucket. The copy is written after the
   registry's row and only for that row, and is never written first.
7. **The `studio` Worker's own hostnames are reserved**, and so are names
   under suffixes that the platform's configuration lists. They cannot be
   bound to a site.
8. **In 0.1.0, binding a hostname is an operator's action.** Nothing yet
   proves that a tenant controls a domain; until that proof is designed,
   a tenant cannot bind a hostname by itself.
9. **In 0.1.0, a binding cannot be removed.** Removing one safely has to
   stop a writer that was delayed from writing a copy after the removal.
   [The tenancy page](../design/tenancy.md) describes the problem and the
   plan.

## Alternatives

- **Full IDNA processing now.** The correct answer in the end. It brings
  a large table of Unicode data into the core and several choices that
  nobody has made yet: which version of the rules, which characters are
  allowed. ASCII forms are exact and enough for now.
- **Trust the platform's list of custom hostnames as the mapping.** The
  mapping would then live in an API of the platform that the Worker
  cannot read during a request on the plans in question.

## Consequences

- A hostname in a key of the bucket needs no escaping, and cannot contain
  a separator.
- A tenant with an internationalised domain has to enter its ASCII form
  for now.
- The proof of control over a domain, the certificate for it and the
  removal of a binding are designed together, in the milestone that works
  on a real account.

## Revisit when

- The interface for hostnames is designed: then the conversion of
  internationalised names is decided.
- Cloudflare's rules for custom hostnames turn out to accept less or more
  than rule 1. They are checked on a real account.
