# Review request NNN-UU, round N

**Unit.** A link to the unit.
**Commit.** The commit of `main` that completes the unit, in full.
**Continuous integration.** The run for that commit, and its result.

<!--
One request for each unit and round. A request is not edited after it is
handed in: corrections are further commits and a further round.
Report what was run and what was not. Nothing is reported as passed that
was not executed on the commit that is named. Remove these comments.
-->

## What was done

A few sentences, and the list of commits with one line each.

## The acceptance checks

For each check of the unit, by its number: how it is met, and where the
evidence is.

| Check | Met? | Evidence |
|---|---|---|
| 1 | Yes / No / In part | … |

## What was run

| Command | On commit | Result | Duration, peak temperature |
|---|---|---|---|
| `python3 tools/gate.py …` | … | … | … |

## What was not done or not run

Everything that the unit asks for and that is missing, with the reason.
*Nothing* is a statement, and it is relied on.

## Checks that were shown to fail

For each test or check that the unit added: the defect that was put back,
the check that failed, and that the file is as it was.

| New check | Defect put back | Failed as expected? |
|---|---|---|
| … | … | … |

## Noticed, and not decided

What the implementer saw and left to the architect: something unclear in
the handoff, a sentence of the documentation that the code does not bear
out, a risk, an idea.

## Questions

What needs an answer before the next unit.
