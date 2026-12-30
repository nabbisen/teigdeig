"""What is never committed (the repository is public).

* Nothing that describes a person's machine: a home directory, a network
  or hardware address.
* No address of a person: the project is reached through its repository.
* No secret, and no file that usually holds one.
* Nothing of the private working folders that some working copies have
  beside the repository's own files, and no mention of them.
* Text files only, in UTF-8.

The check reads every file that git tracks or would track. It reports the
place and the kind of what it found, never the text itself.
"""

from __future__ import annotations

import re
from pathlib import Path

from .common import ROOT, relative, tracked_files

# The private working folder. It is spelled in two parts so that this file
# does not name it.
PRIVATE_FOLDER = ".git-" + "exclude"

FORBIDDEN_NAMES = re.compile(
    r"(^|/)(\.env(\..*)?|\.dev\.vars(\..*)?|credentials\.json|id_(rsa|ed25519|ecdsa)|.*\.(pem|key|p12|pfx))$"
)

PATTERNS: list[tuple[str, re.Pattern[str]]] = [
    ("a home directory", re.compile(r"(/home/[a-z_][a-z0-9_-]*/|/Users/[A-Za-z][A-Za-z0-9._-]*/|[A-Za-z]:\\Users\\)")),
    ("the private working folder", re.compile(re.escape(PRIVATE_FOLDER))),
    ("a hardware address", re.compile(r"\b[0-9A-Fa-f]{2}(:[0-9A-Fa-f]{2}){5}\b")),
    ("a private key", re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----")),
    (
        "something shaped like a token",
        re.compile(r"\b(gh[pousr]_[A-Za-z0-9]{36,}|github_pat_[A-Za-z0-9_]{40,}|AKIA[0-9A-Z]{16}|xox[abpr]-[A-Za-z0-9-]{10,})\b"),
    ),
]

EMAIL = re.compile(r"[A-Za-z0-9._%+-]+@([A-Za-z0-9-]+\.)+[A-Za-z]{2,}")
# Addresses that are nobody's: the names reserved for examples.
EXAMPLE_DOMAINS = re.compile(r"@([A-Za-z0-9-]+\.)*(example|invalid|test|localhost)(\.(com|org|net))?$")

# Four numbers between dots that are not part of a longer run of them. A
# full stop may follow: an address can end a sentence.
IPV4 = re.compile(r"(?<!\d)(?<!\d\.)(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})(?!\d)(?!\.\d)")
# This machine, "any address", and the ranges reserved for documentation.
HARMLESS_IPV4 = re.compile(r"^(127\.\d+\.\d+\.\d+|0\.0\.0\.0|192\.0\.2\.\d+|198\.51\.100\.\d+|203\.0\.113\.\d+)$")

# Files that other tools write, where a version number may look like an
# address. They are still checked for everything else.
GENERATED = {"Cargo.lock", "package-lock.json"}


def problems(root: Path = ROOT) -> list[str]:
    return scan(tracked_files(root), root)


def scan(paths: list[Path], root: Path) -> list[str]:
    """What is wrong with these files of the tree at `root`."""
    found: list[str] = []
    for path in paths:
        name = relative(path, root)
        if FORBIDDEN_NAMES.search(name):
            found.append(f"{name}: a file of this name usually holds a secret")
        try:
            text = path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            found.append(f"{name}: not a text file in UTF-8")
            continue
        for number, line in enumerate(text.split("\n"), start=1):
            for what, pattern in PATTERNS:
                if pattern.search(line):
                    found.append(f"{name}:{number}: {what}")
            for match in EMAIL.finditer(line):
                if not EXAMPLE_DOMAINS.search(match.group(0)):
                    found.append(f"{name}:{number}: an address of a person or a service")
            if path.name not in GENERATED:
                for match in IPV4.finditer(line):
                    octets = [int(octet) for octet in match.groups()]
                    if all(octet <= 255 for octet in octets) and not HARMLESS_IPV4.match(match.group(0)):
                        found.append(f"{name}:{number}: a network address")
    return found
