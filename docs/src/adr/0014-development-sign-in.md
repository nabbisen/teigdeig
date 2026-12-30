# 0014 — Sign-in for development only, until identity is decided

**Status.** Accepted

## Context

The studio's interface must know who is calling before it can authorize
anything. How people will really sign in — a provider of identity,
passkeys, single sign-on for organisations, service credentials for
machines — is a decision with consequences for security, for cost and for
the product, and it has not been made. It gets its own RFC and its own
milestone.

The foundation still has to exercise authorization from end to end, with
several principals in several roles. It needs some way to say "this
request is from that principal". Whatever that way is, it must be
impossible to mistake for real authentication and impossible to switch on
by accident where real data lives.

## Decision

1. The foundation has exactly one way to sign in, called *development
   sign-in*. A request names its principal in a header and proves nothing
   about being that principal. It carries a key that is shared by everyone
   who can start the local system.
2. Development sign-in works only when the Worker's configuration says
   all of the following:
   - the environment is `development`;
   - a development key of at least 32 characters is set.
3. In every other case **every request to the studio is refused**, before
   any routing, with an answer that says that sign-in is not configured.
   There is no fallback, no anonymous access and no default principal.
4. The committed configuration files do not declare the environment and
   contain no key. The local tools generate a new key for every run and
   pass both values to the local runtime only. A deployment made from the
   repository as it is therefore refuses everything.
5. The key is compared in constant time. The key and the header are never
   logged.
6. **Version 0.1.0 must not be deployed for use.** This is stated in the
   README, in the security policy and in the roadmap, and it stays true
   until the identity RFC is done.
7. The rest of the system sees a principal's identifier and nothing of
   how it was established. Replacing development sign-in changes one
   module.

## Alternatives

- **No authentication at all in the foundation.** Then authorization
  could not be tested from end to end, and the first real sign-in would
  be fitted into handlers that never expected one.
- **Decide identity now.** A decision of this weight, made in the first
  days without the owner and without evidence, would be made badly.
- **A static list of users and passwords.** It would look like the real
  thing, and somebody would use it as the real thing.

## Consequences

- Authorization is exercised by every test of the interface from the
  first day.
- Nothing can be run in production. That is intended.
- The name "development sign-in" appears in the code, in the
  configuration and in the answers, so that nobody takes it for more.

## Revisit when

The identity RFC is accepted. This record is then superseded, and
development sign-in either stays as a tool for local work only, behind the
same conditions, or is removed.
