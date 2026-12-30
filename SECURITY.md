# Security policy

## The state of the project

teigdeig has one release, 0.1.0, the foundation. **It must not be
deployed.** Its only sign-in is one for development, which proves
nothing about who is calling, and the configuration in this repository
makes a deployed Worker refuse every request.

That the development sign-in lets the holder of its key act as anybody is
therefore known and intended, and not a vulnerability. What the foundation
protects, what it does not protect yet, and what must exist before a real
tenant does, is written in the book: `docs/src/design/security.md`.

## Supported versions

The newest release, and the newest commit of `main`. Reports against
either are welcome. Nothing is deployed anywhere, and no earlier version
exists.

## Reporting a vulnerability

**Please do not describe a vulnerability in a public issue.**

Report it privately through GitHub: on the repository's *Security* tab,
choose *Report a vulnerability*.

Should that choice not be offered, open an issue that says only that you have
a report of security to make — no details — and a maintainer will arrange
a private way to receive it.

Helpful in a report:

- the commit that you examined;
- what an attacker can do, and what they need for it;
- the steps, or a test, that show it.

## What to expect

A report is acknowledged, examined, and answered with what was found and
what will be done. The project has no fixed times for this yet, and makes
no promise that it could not keep.

## What is of most interest

- A way for one tenant to read, change or disturb another.
- A way for unpublished content to reach the public side.
- A way to make a site serve something that its tenant did not publish.
- A way to bind or take over a hostname.
- A defect in the project's own checks that lets one of the above pass
  unnoticed.
