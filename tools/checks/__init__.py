"""The checks of the `policy` gate.

Each module states one rule of the project that no compiler checks, and
finds where the working copy breaks it. A module has a docstring that says
what the rule is and where it is decided, and a function `problems()` that
returns one line for each thing that is wrong.

Run them all with `python3 tools/gate.py policy`.
"""

CHECKS = ("layers", "proofs", "bindings", "placement", "versions", "release", "workflows", "book", "rfcs", "content")
