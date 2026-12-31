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

from .common import PRIVATE_FOLDER, ROOT, Alternative, either, relative, tracked_files

# The names of files that usually hold a secret.
FORBIDDEN_NAMES = (
    Alternative(r"\.env", ".env"),
    Alternative(r"\.env\..*", "workers/studio/.env.local"),
    Alternative(r"\.dev\.vars", "workers/studio/.dev.vars"),
    Alternative(r"\.dev\.vars\..*", ".dev.vars.local"),
    Alternative(r"credentials\.json", "keys/credentials.json"),
    Alternative("id_rsa", "keys/id_rsa"),
    Alternative("id_ed25519", "keys/id_ed25519"),
    Alternative("id_ecdsa", "keys/id_ecdsa"),
    Alternative(r".*\.pem", "keys/site.pem"),
    Alternative(r".*\.key", "keys/site.key"),
    Alternative(r".*\.p12", "keys/site.p12"),
    Alternative(r".*\.pfx", "keys/site.pfx"),
)

# What a line may not hold, and how it is written. The samples are spelled in
# parts, so that this file holds none of them.
PATTERNS = (
    (
        "a home directory",
        (
            Alternative(r"/home/[a-z_][a-z0-9_-]*/", "in /ho" + "me/somebody/work"),
            Alternative(r"/Users/[A-Za-z][A-Za-z0-9._-]*/", "in /Us" + "ers/Somebody/work"),
            Alternative(r"[A-Za-z]:\\Users\\", "in C:\\Us" + "ers\\somebody"),
        ),
    ),
    ("the private working folder", (Alternative(re.escape(PRIVATE_FOLDER), "in " + PRIVATE_FOLDER + "/tasks"),)),
    (
        "a hardware address",
        (Alternative(r"\b[0-9A-Fa-f]{2}(:[0-9A-Fa-f]{2}){5}\b", "the card 00:1b:" + "44:11:3a:b7"),),
    ),
    ("a private key", (Alternative(r"-----BEGIN [A-Z ]*PRIVATE KEY-----", "-----BEGIN OPENSSH " + "PRIVATE KEY-----"),)),
    (
        "something shaped like a token",
        (
            Alternative(r"\bghp_[A-Za-z0-9]{36,}\b", "gh" + "p_" + "a1B2" * 9),
            Alternative(r"\bgho_[A-Za-z0-9]{36,}\b", "gh" + "o_" + "a1B2" * 9),
            Alternative(r"\bghu_[A-Za-z0-9]{36,}\b", "gh" + "u_" + "a1B2" * 9),
            Alternative(r"\bghs_[A-Za-z0-9]{36,}\b", "gh" + "s_" + "a1B2" * 9),
            Alternative(r"\bghr_[A-Za-z0-9]{36,}\b", "gh" + "r_" + "a1B2" * 9),
            Alternative(r"\bgithub_pat_[A-Za-z0-9_]{40,}\b", "github" + "_pat_" + "a1B2" * 10),
            Alternative(r"\bAKIA[0-9A-Z]{16}\b", "AK" + "IA" + "A1B2" * 4),
            Alternative(r"\bxoxa-[A-Za-z0-9-]{10,}\b", "xo" + "xa-" + "a1B2" * 3),
            Alternative(r"\bxoxb-[A-Za-z0-9-]{10,}\b", "xo" + "xb-" + "a1B2" * 3),
            Alternative(r"\bxoxp-[A-Za-z0-9-]{10,}\b", "xo" + "xp-" + "a1B2" * 3),
            Alternative(r"\bxoxr-[A-Za-z0-9-]{10,}\b", "xo" + "xr-" + "a1B2" * 3),
        ),
    ),
)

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


def scan(
    paths: list[Path],
    root: Path,
    names: tuple[Alternative, ...] = FORBIDDEN_NAMES,
    patterns: tuple[tuple[str, tuple[Alternative, ...]], ...] = PATTERNS,
) -> list[str]:
    """What is wrong with these files of the tree at `root`."""
    found: list[str] = []
    forbidden = re.compile(f"(^|/){either(names)}$")
    lines = [(what, re.compile(either(forms))) for what, forms in patterns]
    for path in paths:
        name = relative(path, root)
        if forbidden.search(name):
            found.append(f"{name}: a file of this name usually holds a secret")
        try:
            text = path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            found.append(f"{name}: not a text file in UTF-8")
            continue
        for number, line in enumerate(text.split("\n"), start=1):
            for what, pattern in lines:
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
