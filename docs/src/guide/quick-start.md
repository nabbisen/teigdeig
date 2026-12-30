# Quick start

This page takes you from a fresh copy of the repository to a tenant with a
published entry, on your own machine. Nothing is installed outside the
working copy, and nothing leaves your machine.

> teigdeig 0.1.0 runs locally and only locally. It has a sign-in for
> development, which proves nothing about who is calling.

## What you need

- [Rust](https://rustup.rs), installed with `rustup`. The repository pins
  its own toolchain, and `rustup` fetches it on first use.
- Node.js 22.19 or newer, with `npm`, for the local runtime.
- Python 3.11 or newer, for the project's tools. They use the standard
  library only.
- A C compiler, which some of the tools need when they are built.

## Set up

```sh
python3 tools/dev.py setup
```

This builds the pinned tools from source into `.tools/` and installs the
local runtime into `node_modules/`. The first run takes several minutes;
later runs find the tools and finish at once.

## Run the demo

```sh
python3 tools/dev.py demo
```

The command builds both Workers, starts them in the local runtime, and
takes the shortest way from nothing to a published entry: it creates a
principal, a tenant with one site, binds the hostname `demo.localhost`,
writes an entry, marks it ready and publishes.

It then prints a few `export` lines. Copy them into a second terminal. They
set the address of the runtime, the development key of this run, and the
identifiers that the demo made:

```sh
export TEIGDEIG_URL=http://127.0.0.1:8787
export TEIGDEIG_KEY=…
export TEIGDEIG_OPERATOR=prn_…
export TEIGDEIG_OWNER=prn_…
export TEIGDEIG_TENANT=ten_…
export TEIGDEIG_SITE=sit_…
```

Everything is kept in memory. When you stop the demo with Ctrl-C, it is
gone, and the next run starts empty with a new key.

## Read the site, as anybody

A request names the site by its `Host` header. No sign-in is involved:
these are the public documents of the tenant.

```sh
curl -H "Host: demo.localhost" $TEIGDEIG_URL/content/v0/index.json
curl -H "Host: demo.localhost" $TEIGDEIG_URL/content/v0/entries/article/welcome.json
```

Any other hostname answers "not found", whatever the path:

```sh
curl -H "Host: nobody.example" $TEIGDEIG_URL/content/v0/index.json
```

## Work in the studio, as the owner

The studio answers on its own hostname and only to a request that signs
in. This small function saves typing:

```sh
studio() {
  curl -sS -H "Host: studio.localhost" \
    -H "Authorization: Bearer $TEIGDEIG_KEY" \
    -H "Teigdeig-Principal: $TEIGDEIG_OWNER" "$@"
}
```

Look at the tenant and at its entries:

```sh
studio $TEIGDEIG_URL/v0/tenants/$TEIGDEIG_TENANT
studio $TEIGDEIG_URL/v0/tenants/$TEIGDEIG_TENANT/entries
```

Take the identifier of the entry (`ent_…`) from the second answer:

```sh
ENTRY=ent_…
```

### Change the entry

Save a second revision. `based_on` says which revision you were looking
at: if somebody else saved in the meantime, the request is refused and
nothing is overwritten.

```sh
studio -H "Content-Type: application/json" \
  -d '{"based_on": 1, "fields": {"title": "Welcome", "body": "Changed, and not published yet."}}' \
  $TEIGDEIG_URL/v0/tenants/$TEIGDEIG_TENANT/entries/$ENTRY/revisions
```

Read the public document again. It has not changed. Saving is not
publishing.

### Decide what the next release contains

```sh
studio -X PUT -H "Content-Type: application/json" -d '{"revision": 2}' \
  $TEIGDEIG_URL/v0/tenants/$TEIGDEIG_TENANT/entries/$ENTRY/ready
```

The public document has still not changed. Marking is not publishing
either.

### Publish

```sh
studio -H "Content-Type: application/json" -H "Idempotency-Key: second" \
  -d '{"kind": "publish"}' \
  $TEIGDEIG_URL/v0/tenants/$TEIGDEIG_TENANT/sites/$TEIGDEIG_SITE/publications
```

The answer is the publication, in the state `published`. Now the public
document is the new one. Sending the same request again, with the same
`Idempotency-Key`, publishes nothing twice: it returns the same
publication.

### Go back

Every release stays. List them, newest first, and serve the first one
again:

```sh
studio $TEIGDEIG_URL/v0/tenants/$TEIGDEIG_TENANT/sites/$TEIGDEIG_SITE/releases

studio -H "Content-Type: application/json" -H "Idempotency-Key: back" \
  -d '{"kind": "reactivate", "release": "rel_…"}' \
  $TEIGDEIG_URL/v0/tenants/$TEIGDEIG_TENANT/sites/$TEIGDEIG_SITE/publications
```

The public document is the old one again. Going back builds nothing and
changes no entry: it moves the site's pointer to a release that already
exists. It lasts until the next publish, which builds from what is marked
ready — here, revision 2 again.

## See the boundary

The operator runs the platform and is not a member of the tenant. Ask for
the tenant as the operator:

```sh
curl -sS -H "Host: studio.localhost" \
  -H "Authorization: Bearer $TEIGDEIG_KEY" \
  -H "Teigdeig-Principal: $TEIGDEIG_OPERATOR" \
  $TEIGDEIG_URL/v0/tenants/$TEIGDEIG_TENANT
```

The answer is "not found" — the same answer as for a tenant that does not
exist.

## Where to go from here

- Everything that the studio's interface can do:
  [the reference](../reference/development-api.md).
- What the public can read, and how:
  [what the public gets](../reference/public-contract.md).
- How to work on teigdeig itself: [development](../project/development.md).
- An empty runtime without the demo's tenant: `python3 tools/dev.py serve`.
