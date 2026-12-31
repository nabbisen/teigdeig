"""The local runtime, as a client sees it: start it, talk to it, stop it."""

from __future__ import annotations

import contextlib
import http.client
import json
import subprocess

from tooling import PROBE, ROOT, WORKERS


class Failed(Exception):
    """Something did not hold."""


class Reply:
    def __init__(self, status: int, headers: dict[str, str], body: bytes) -> None:
        self.status = status
        self.headers = headers
        self.body = body

    @property
    def json(self):
        return json.loads(self.body)

    @property
    def problem(self) -> str:
        return self.json.get("type", "").removeprefix("urn:teigdeig:problem:")


class Runtime:
    """Both Workers in the local runtime, with empty stores in memory.

    The runtime listens on the loopback interface only. A request names the
    site or the studio by its `Host` header.

    With `for_tests`, two more Workers run that are no part of teigdeig:
    the probe, which tries the adapters of the Workers, and one that lets a
    test damage what was published (see tools/serve.mjs).
    """

    def __init__(self, port: int = 0, for_tests: bool = False) -> None:
        for worker in (*WORKERS, PROBE) if for_tests else WORKERS:
            if not (ROOT / "workers" / worker / "build" / "index.js").is_file():
                raise Failed(f"the Worker {worker} is not built; run: python3 tools/dev.py build")
        command = ["node", str(ROOT / "tools" / "serve.mjs"), "--port", str(port)]
        self.process = subprocess.Popen(
            command + (["--for-tests"] if for_tests else []),
            cwd=ROOT,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
        )
        assert self.process.stdout is not None
        line = self.process.stdout.readline()
        if not line:
            raise Failed("the local runtime did not start")
        ready = json.loads(line)
        self.port: int = ready["port"]
        self.studio_host: str = ready["studio_host"]
        self.key: str = ready["key"]
        self.operator: str = ready["operator"]
        self.probe_host: str | None = ready["probe_host"]
        self.damage_host: str | None = ready["damage_host"]

    def stop(self) -> None:
        assert self.process.stdin is not None
        self.process.stdin.close()
        try:
            self.process.wait(timeout=20)
        except subprocess.TimeoutExpired:
            self.process.terminate()
            self.process.wait(timeout=10)

    def send(
        self,
        host: str,
        method: str,
        target: str,
        headers: dict[str, str] | None = None,
        body: bytes | None = None,
    ) -> Reply:
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=30)
        try:
            connection.putrequest(method, target, skip_host=True, skip_accept_encoding=True)
            connection.putheader("Host", host)
            for name, value in (headers or {}).items():
                connection.putheader(name, value)
            if body is not None:
                connection.putheader("Content-Length", str(len(body)))
            connection.endheaders()
            if body is not None:
                # A Worker may answer without reading the body, and the
                # connection be closed while it is still being sent. The
                # answer is there to be read all the same.
                with contextlib.suppress(BrokenPipeError, ConnectionResetError):
                    connection.send(body)
            response = connection.getresponse()
            return Reply(
                response.status,
                {name.lower(): value for name, value in response.getheaders()},
                response.read(),
            )
        finally:
            connection.close()

    def public(self, host: str, target: str, method: str = "GET", **headers: str) -> Reply:
        """A request of the public to a site."""
        return self.send(host, method, target, headers)

    def studio(
        self,
        principal: str,
        method: str,
        target: str,
        body: object | None = None,
        key: str | None = None,
    ) -> Reply:
        """A request to the studio, signed in for a principal."""
        headers = {"Authorization": f"Bearer {self.key}", "Teigdeig-Principal": principal}
        if key is not None:
            headers["Idempotency-Key"] = key
        data = None
        if body is not None:
            headers["Content-Type"] = "application/json"
            data = json.dumps(body).encode()
        elif method != "GET":
            data = b""
        return self.send(self.studio_host, method, target, headers, data)

    def probe(self) -> Reply:
        """Asks the probe for its report: whether the adapters of the
        Workers keep the contracts of their ports in this runtime."""
        if self.probe_host is None:
            raise Failed("the local runtime was not started for tests")
        return self.send(self.probe_host, "GET", "/report")

    def damage(self, key: str, body: bytes | None, sha256: str | None = None) -> None:
        """Puts an object into the bucket of published releases as nothing
        of teigdeig can: with any bytes, with the digest that is given or
        with none. Without a body, removes the object."""
        if self.damage_host is None:
            raise Failed("the local runtime was not started for tests")
        target = f"/{key}" if sha256 is None else f"/{key}?sha256={sha256}"
        reply = self.send(self.damage_host, "DELETE" if body is None else "PUT", target, body=body)
        if reply.status != 204:
            raise Failed(f"the object {key} could not be changed: {reply.status} {reply.body[:300]!r}")
