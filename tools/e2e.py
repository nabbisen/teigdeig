#!/usr/bin/env python3
"""Run both Workers in the local runtime and take the whole way once.

The native tests prove the rules against real SQL and a bucket in memory.
This run proves what they cannot:

* that the adapters to D1 and R2 keep in the runtime what their ports
  promise. The probe (workers/probe) asks them for every promise, with the
  checks that the native tests run on their stand-ins, and nothing of its
  report may fail;
* that the built Workers start, that requests are routed by hostname, and
  that the public path streams what was published;
* what everybody is told when the bucket does not hold what a manifest
  names. Nothing of teigdeig can bring that about, so the tool that runs
  the local runtime lets this test do it.

Usage:
    python3 -B tools/e2e.py [--observe]

    --observe   also print what was merely observed of the runtime: things
                that the design does not rest on, recorded on the
                validation page of the documentation

The Workers must have been built (`python3 tools/dev.py build`). The exit
status is 0 when every check holds and 1 when one does not.
"""

from __future__ import annotations

import hashlib
import sys

from runtime import Failed, Reply, Runtime

PUBLIC_HOST = "www.north.example"
OTHER_HOST = "www.south.example"
INDEX = "/content/v0/index.json"
BREAD = "/content/v0/entries/article/bread.json"


class Run:
    def __init__(self, runtime: Runtime, observe: bool) -> None:
        self.runtime = runtime
        self.observe = observe
        self.checks = 0
        self.promises: dict[str, int] = {}
        self.observations: list[str] = []

    def check(self, what: str, holds: bool, detail: object = "") -> None:
        self.checks += 1
        if not holds:
            raise Failed(f"{what}: {detail}" if detail != "" else what)

    def status(self, what: str, reply: Reply, expected: int) -> Reply:
        self.check(what, reply.status == expected, f"{reply.status} {reply.body[:300]!r}")
        return reply

    def note(self, text: str) -> None:
        self.observations.append(text)

    # ---------------------------------------------------------- the ports

    def ports(self) -> None:
        """Reads the report of the probe. Every promise that does not hold
        is said, not only the first."""
        report = self.status("the probe reports", self.runtime.probe(), 200).json
        self.check("the report is the probe's", report.get("format") == "teigdeig.probe/0", report.get("format"))
        asked: dict[str, int] = {}
        broken = []
        for check in report["checks"]:
            asked[check["port"]] = asked.get(check["port"], 0) + 1
            if check["holds"] is not True:
                broken.append(f"{check['port']}: {check['name']}: found {check['found']}")
        self.checks += len(report["checks"]) - len(broken)
        for line in broken:
            print(f"e2e: an adapter does not keep what its port promises: {line}", file=sys.stderr)
        if broken:
            raise Failed(f"{len(broken)} of {len(report['checks'])} promises of the ports do not hold in the runtime")
        self.check("every port was asked", sorted(asked) == ["bucket", "runtime", "sql"], asked)
        self.promises = asked
        for seen in report["observations"]:
            self.note(f"{seen['port']}: {seen['name']}: {seen['found']}")

    # ------------------------------------------------------------- damage

    def damaged(self, tenant: str, publications: str, owner: str, served: bytes, ready: bytes, home: str) -> None:
        """What everybody is told when the bucket does not hold what a
        manifest names. `served` is the document that the site serves, and
        `ready` the document that the next release would contain."""
        runtime = self.runtime

        def key_of(document: bytes) -> str:
            return f"v1/tenants/{tenant}/blobs/sha256/{hashlib.sha256(document).hexdigest()}"

        def restore(document: bytes) -> None:
            runtime.damage(key_of(document), document, hashlib.sha256(document).hexdigest())

        def unavailable(what: str) -> None:
            for method in ("GET", "HEAD"):
                reply = runtime.public(PUBLIC_HOST, BREAD, method=method)
                self.status(f"{what}: {method} is told that the site is unavailable", reply, 503)
                self.check(f"{what}: nothing of the object is sent", b"Flour" not in reply.body, reply.body)
                self.check(f"{what}: the client is told when to come again", reply.headers.get("retry-after") == "5")

        def served_again() -> None:
            restore(served)
            reply = runtime.public(PUBLIC_HOST, BREAD)
            self.check("the document is served again once the object is what it was", (reply.status, reply.body) == (200, served), reply.status)

        # The tool writes an object as publication writes it: the site
        # serves what was put back. The checks below would prove nothing
        # without this one.
        served_again()

        # The document of the release that is served.
        runtime.damage(key_of(served), served)
        unavailable("an object without a digest")
        etag = '"' + hashlib.sha256(served).hexdigest() + '"'
        kept = runtime.public(PUBLIC_HOST, BREAD, **{"If-None-Match": etag})
        self.status("a client that has the document is not asked to give it up", kept, 304)
        served_again()
        runtime.damage(key_of(served), b'{"tampered":"Flour"}', hashlib.sha256(b'{"tampered":"Flour"}').hexdigest())
        unavailable("an object with other bytes")
        served_again()
        runtime.damage(key_of(served), None)
        unavailable("an object that is gone")
        served_again()

        # The document of the release that would be made next: a release is
        # not activated on top of an object that is not its document.
        before = runtime.studio(owner, "GET", home).json["sites"][0]
        runtime.damage(key_of(ready), ready)
        failed = runtime.studio(owner, "POST", publications, {"kind": "publish"}, key="on-damage")
        self.status("a publication on an object that is not its document fails", failed, 500)
        self.check("the failure is a problem of its own", failed.problem == "publication-failed", failed.body)
        publication = failed.json["publication"]
        self.check(
            "the publication says what was found",
            (publication["state"], publication["failure"]["code"]) == ("failed", "integrity-mismatch"),
            publication,
        )
        after = runtime.studio(owner, "GET", home).json["sites"][0]
        self.check("a publication that failed moved nothing", after == before, after)
        self.check("the site serves what it served", runtime.public(PUBLIC_HOST, BREAD).body == served)
        again = runtime.studio(owner, "POST", publications, {"kind": "publish"}, key="on-damage")
        self.status("the same request is told the same", again, 500)
        self.check("it made no second publication", again.json["publication"]["id"] == publication["id"])

        restore(ready)
        mended = runtime.studio(owner, "POST", publications, {"kind": "publish"}, key="mended")
        self.status("once the object is what it was, a new request is published", mended, 201)
        self.check("the public sees the release", runtime.public(PUBLIC_HOST, BREAD).body == ready)

    # ------------------------------------------------------------ the way

    def go(self) -> None:
        runtime = self.runtime
        operator = runtime.operator
        self.ports()

        # Nothing is there yet, and nothing answers without a sign-in.
        self.status("an unknown hostname is not found", runtime.public(PUBLIC_HOST, INDEX), 404)
        unsigned = runtime.send(runtime.studio_host, "GET", "/v0/me")
        self.status("the studio refuses a request that does not sign in", unsigned, 401)
        self.check("the refusal is a problem document", unsigned.problem == "not-signed-in")

        # The operator records people and gives two of them a tenant each.
        def principal(name: str) -> str:
            reply = runtime.studio(operator, "POST", "/v0/principals", {"display_name": name})
            return self.status(f"the operator records {name}", reply, 201).json["id"]

        ada, ben, cyd = principal("Ada"), principal("Ben"), principal("Cyd")

        def tenant(slug: str, owner: str, host: str) -> tuple[str, str]:
            reply = runtime.studio(
                operator, "POST", "/v0/tenants", {"slug": slug, "name": slug.title(), "owner": owner}
            )
            created = self.status(f"the operator creates the tenant {slug}", reply, 201).json
            ids = created["tenant"]["id"], created["site"]["id"]
            bound = runtime.studio(
                operator, "PUT", f"/v0/hostnames/{host}", {"tenant": ids[0], "site": ids[1]}
            )
            self.status(f"the operator binds {host}", bound, 200)
            return ids

        north, north_site = tenant("north", ada, PUBLIC_HOST)
        south, south_site = tenant("south", cyd, OTHER_HOST)
        home = f"/v0/tenants/{north}"
        self.status("a bound hostname without a release is not found", runtime.public(PUBLIC_HOST, INDEX), 404)

        me = self.status("a member finds her tenants", runtime.studio(ada, "GET", "/v0/me"), 200).json
        self.check("the tenant is listed with the role", me["tenants"] == [
            {"id": north, "slug": "north", "name": "North", "state": "active", "role": "owner"}
        ], me)

        # The only owner cannot stop being one, and is told so.
        kept = runtime.studio(ada, "PUT", f"{home}/members/{ada}", {"role": "editor"})
        self.status("the last owner keeps the role", kept, 409)
        self.check("the refusal says why", kept.problem == "last-owner", kept.body)
        members = runtime.studio(ada, "GET", f"{home}/members").json["members"]
        self.check("the members are as they were", members == [{"principal": ada, "role": "owner"}], members)

        # Roles: the owner adds an editor; the editor writes and cannot publish.
        self.status(
            "the owner adds an editor",
            runtime.studio(ada, "PUT", f"{home}/members/{ben}", {"role": "editor"}),
            200,
        )
        written = self.status(
            "the editor writes an entry",
            runtime.studio(
                ben,
                "POST",
                f"{home}/entries",
                {"schema": "article", "slug": "bread", "fields": {"title": "Bread", "body": "Flour.\nWater."}},
            ),
            201,
        )
        entry = written.json["entry"]["id"]
        self.check("the entry has a first revision", written.json["revision"]["number"] == 1)
        invalid = runtime.studio(
            ben, "POST", f"{home}/entries", {"schema": "article", "slug": "rye", "fields": {"title": ""}}
        )
        self.status("an invalid entry is refused", invalid, 422)
        self.check(
            "every problem of the input is named",
            sorted(invalid.json["problems"]) == ["fields.body", "fields.title"],
            invalid.json,
        )
        ready = f"{home}/entries/{entry}/ready"
        refused = runtime.studio(ben, "PUT", ready, {"revision": 1})
        self.status("an editor does not decide what is published", refused, 403)
        self.check("the refusal names the permission", refused.json.get("permission") == "content.mark-ready")
        self.status("the owner marks the revision ready", runtime.studio(ada, "PUT", ready, {"revision": 1}), 200)
        self.status("marking publishes nothing", runtime.public(PUBLIC_HOST, INDEX), 404)

        # Isolation, in the runtime: the other tenant's owner finds nothing.
        self.status("a tenant of another is not found", runtime.studio(cyd, "GET", home), 404)
        self.status(
            "an entry of another is not found under one's own tenant",
            runtime.studio(cyd, "GET", f"/v0/tenants/{south}/entries/{entry}"),
            404,
        )
        self.status("the operator is no member", runtime.studio(operator, "GET", home), 404)

        # Publication.
        publications = f"{home}/sites/{north_site}/publications"
        made = self.status(
            "the owner publishes",
            runtime.studio(ada, "POST", publications, {"kind": "publish"}, key="first"),
            201,
        )
        first = made.json
        self.check("the publication is published", first["state"] == "published", first)
        self.check(
            "the answer says where the publication is",
            made.headers.get("location") == f"{home}/publications/{first['id']}",
            made.headers,
        )
        found = self.status(
            "the publication is where the answer said",
            runtime.studio(ada, "GET", made.headers.get("location", "")),
            200,
        )
        self.check("it is the same publication there", found.json == first, found.json)
        again = self.status(
            "the same request again makes nothing",
            runtime.studio(ada, "POST", publications, {"kind": "publish"}, key="first"),
            200,
        )
        self.check("the same key is the same publication", again.json == first, again.json)
        other = runtime.studio(ada, "POST", publications, {"kind": "reactivate", "release": first["release"]}, key="first")
        self.status("a key that was used for another request is refused", other, 409)
        self.check("the refusal says so", other.problem == "idempotency-key-reused", other.body)
        overview = runtime.studio(ada, "GET", home).json
        self.check(
            "the site serves the release, activated once",
            (overview["sites"][0]["active_release"], overview["sites"][0]["generation"])
            == (first["release"], 1),
            overview["sites"][0],
        )

        # The public path.
        expected = (
            b'{"format":"teigdeig.content-entry/0","schema":"article","schema_version":1,'
            b'"slug":"bread","fields":{"body":"Flour.\\nWater.","title":"Bread"}}'
        )
        document = self.status("the public reads the entry", runtime.public(PUBLIC_HOST, BREAD), 200)
        self.check("the document is what was published, byte for byte", document.body == expected, document.body)
        etag = '"' + hashlib.sha256(expected).hexdigest() + '"'
        headers = document.headers
        self.check("the validator is the digest of the document", headers.get("etag") == etag, headers)
        self.check("the length is announced", headers.get("content-length") == str(len(expected)), headers)
        for name, value in {
            "content-type": "application/json",
            "cache-control": "no-cache",
            "x-content-type-options": "nosniff",
            "access-control-allow-origin": "*",
            "access-control-expose-headers": "ETag, Retry-After",
            "referrer-policy": "no-referrer",
            "content-security-policy": "default-src 'none'; frame-ancestors 'none'",
        }.items():
            self.check(f"the document has the header {name}", headers.get(name) == value, headers)

        # The delivery crate is never given a query string: the Worker drops
        # it, and only a request to the Worker can show that it does.
        def whole(reply: Reply) -> tuple[int, dict[str, str], bytes]:
            return reply.status, reply.headers, reply.body

        for query in ("?v=2", "?", "?path=/content/v0/index.json"):
            queried = runtime.public(PUBLIC_HOST, BREAD + query)
            self.check(
                f"a query string changes nothing of a public answer ({query})",
                whole(queried) == whole(document),
                (whole(document), whole(queried)),
            )
        index = self.status("the public reads the index", runtime.public(PUBLIC_HOST, INDEX), 200).json
        self.check("the index lists the entry", [line["path"] for line in index["entries"]] == [BREAD], index)

        unchanged = runtime.public(PUBLIC_HOST, BREAD, **{"If-None-Match": etag})
        self.status("a document that the client has is not sent again", unchanged, 304)
        self.check("an answer without a document has no body", unchanged.body == b"")
        head = self.status("HEAD is answered", runtime.public(PUBLIC_HOST, BREAD, method="HEAD"), 200)
        self.check("HEAD has no body", head.body == b"")
        self.check("HEAD has the validator", head.headers.get("etag") == etag, head.headers)
        self.note(f"HEAD of a document: content-length is {head.headers.get('content-length')!r}")

        self.status("a path that the release does not have", runtime.public(PUBLIC_HOST, "/content/v0/x.json"), 404)
        self.status("the other tenant's hostname serves nothing of this one", runtime.public(OTHER_HOST, BREAD), 404)
        self.status("a hostname that nobody bound", runtime.public("www.nobody.example", BREAD), 404)
        self.status("the studio's interface is not on a public hostname", runtime.public(PUBLIC_HOST, "/v0/me"), 404)
        for method in ("POST", "PUT", "DELETE", "PROPFIND"):
            refused = runtime.public(PUBLIC_HOST, BREAD, method=method)
            self.status(f"the public path does not answer {method}", refused, 405)
            self.check("the refusal says what is allowed", refused.headers.get("allow") == "GET, HEAD")
        lower = runtime.public(PUBLIC_HOST, BREAD, method="get")
        self.note(f"a method in lower case (get) on the public path: {lower.status}")
        upper = runtime.public("WWW.North.Example", BREAD)
        self.status("a hostname is not case-sensitive", upper, 200)
        ported = runtime.public(f"{PUBLIC_HOST}:8080", BREAD)
        self.note(f"a Host header with a port: {ported.status}")
        forwarded = runtime.public("www.nobody.example", BREAD, **{"X-Forwarded-Host": PUBLIC_HOST})
        self.status("a forwarded hostname decides nothing", forwarded, 404)

        # The studio answers on its own hostname only, and reads no body
        # that it is not going to use.
        elsewhere = runtime.send(
            PUBLIC_HOST, "GET", "/v0/me",
            {"Authorization": f"Bearer {runtime.key}", "Teigdeig-Principal": ada},
        )
        self.status("a signed request on a public hostname reaches no studio", elsewhere, 404)
        large = b" " * (1024 * 1024 + 1)
        too_large = runtime.send(
            runtime.studio_host, "POST", f"{home}/entries",
            {"Authorization": f"Bearer {runtime.key}", "Teigdeig-Principal": ben, "Content-Type": "application/json"},
            large,
        )
        self.status("a body that is too large is refused", too_large, 413)
        unsigned_large = runtime.send(
            runtime.studio_host, "POST", f"{home}/entries", {"Content-Type": "application/json"}, large
        )
        self.status("without a sign-in the size of the body does not matter", unsigned_large, 401)
        odd = runtime.studio(ada, "PROPFIND", "/v0/me")
        self.status("the studio does not take an unknown method for a GET", odd, 405)

        # A second release, a conflict of two authors, and the way back.
        revisions = f"{home}/entries/{entry}/revisions"
        fields = {"title": "Rye bread", "body": "Rye."}
        self.status(
            "the editor saves a second revision",
            runtime.studio(ben, "POST", revisions, {"based_on": 1, "fields": fields}),
            201,
        )
        moved = runtime.studio(ben, "POST", revisions, {"based_on": 1, "fields": fields})
        self.status("a change that is based on an old revision is refused", moved, 409)
        self.check("the conflict says where the entry is", moved.json.get("head_revision") == 2, moved.json)
        runtime.studio(ada, "PUT", ready, {"revision": 2})
        second = runtime.studio(ada, "POST", publications, {"kind": "publish"}, key="second").json
        self.check("the second publication is published", second.get("state") == "published", second)
        rye = runtime.public(PUBLIC_HOST, BREAD).body
        self.check("the public sees the second release", b"Rye bread" in rye, rye)
        self.status("the old validator no longer matches", runtime.public(PUBLIC_HOST, BREAD, **{"If-None-Match": etag}), 200)

        back = runtime.studio(
            ada, "POST", publications, {"kind": "reactivate", "release": first["release"]}, key="back"
        ).json
        self.check("the first release is served again", back.get("state") == "published", back)
        self.check("the public sees the first release", runtime.public(PUBLIC_HOST, BREAD).body == expected)
        overview = runtime.studio(ada, "GET", home).json["sites"][0]
        self.check(
            "the pointer was replaced once for each activation",
            (overview["active_release"], overview["generation"]) == (first["release"], 3),
            overview,
        )
        releases = runtime.studio(ben, "GET", f"{home}/sites/{north_site}/releases").json["releases"]
        self.check("going back made no release", [r["id"] for r in releases] == [second["release"], first["release"]])
        history = runtime.studio(ben, "GET", publications).json["publications"]
        self.check("every publication is on record", [p["kind"] for p in history] == ["reactivate", "publish", "publish"])

        # The other tenant was not touched by any of it.
        theirs = runtime.studio(cyd, "GET", f"/v0/tenants/{south}").json["sites"][0]
        self.check("the other tenant has no release", (theirs["active_release"], theirs["generation"]) == (None, 0), theirs)
        entries = runtime.studio(cyd, "GET", f"/v0/tenants/{south}/entries").json
        self.check("the other tenant has no entries", entries == {"entries": [], "entries_complete": True}, entries)
        _ = south_site

        # What the public and the owner are told when the bucket does not
        # hold what a manifest names. The Workers write to their log what
        # they find, which is what an operator would read.
        print("e2e: the bucket is damaged on purpose; the Workers say what they find:", file=sys.stderr, flush=True)
        self.damaged(north, publications, ada, expected, rye, home)
        print("e2e: the damage is mended", file=sys.stderr, flush=True)
        theirs = runtime.studio(cyd, "GET", f"/v0/tenants/{south}").json["sites"][0]
        self.check("the other tenant is still untouched", (theirs["active_release"], theirs["generation"]) == (None, 0), theirs)


def main(argv: list[str]) -> int:
    observe = "--observe" in argv
    if any(argument not in ("--observe",) for argument in argv):
        print(__doc__, file=sys.stderr)
        return 2
    try:
        runtime = Runtime(for_tests=True)
    except Failed as failure:
        print(f"e2e: FAILED: {failure}", file=sys.stderr)
        return 1
    run = Run(runtime, observe)
    try:
        run.go()
    except Failed as failure:
        print(f"e2e: FAILED after {run.checks} checks: {failure}", file=sys.stderr)
        return 1
    finally:
        runtime.stop()
    promises = ", ".join(f"{port} {count}" for port, count in sorted(run.promises.items()))
    print(f"e2e: {run.checks} checks hold in the local runtime")
    print(f"e2e: among them, what the adapters keep of what their ports promise: {promises}")
    if observe:
        for observation in run.observations:
            print(f"e2e: observed: {observation}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
