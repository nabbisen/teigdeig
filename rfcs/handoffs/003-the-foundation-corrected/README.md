# Handoff for RFC 003 — The foundation, corrected

**RFC.** [RFC 003](../../accepted/003-the-foundation-corrected.md)

The development team read the foundation and showed where its claims are
held by less than the documents say. This handoff is the correction:
seven units, each of which closes one kind of gap and adds the check
that would have found it.

## The units

| Unit | Title | State |
|---|---|---|
| [003-01](./01-a-check-for-each-claim.md) | A check for each claim that had none | Approved, with follow-ups, on 2026-12-31: all nine claims are true, and each has its check. The follow-ups are a step of unit 003-02 and a step of unit 003-06 |
| [003-02](./02-the-policy-gate.md) | The `policy` gate guards what it says | Approved, with follow-ups, on 2026-12-31: the six defects of the reading fail the gate, and the three scripts find nothing unnoticed. The review found two ways past that are older or wider than the unit; they are the first steps of unit 003-03 |
| [003-03](./03-examples-that-must-not-compile.md) | An example that must not compile names its error | Approved, with follow-ups, on 2026-12-31: the three examples are refused with the errors that they name, and what the review of 003-02 found is closed. The follow-ups are the first two steps of unit 003-04 |
| [003-04](./04-sealed-stores.md) | The stores come out of the ports sealed | Approved, with follow-ups, on 2027-01-01: no key exists, the six examples are refused with the codes of the RFC's table, and nine further attempts of the review on the seal were refused. The review found two more ways for product code to know that it is under test; the rule is turned round in the first step of unit 003-05 |
| [003-05](./05-sessions-carry-their-ports.md) | A session carries its ports | Approved, with follow-ups, on 2027-01-01, in two rounds: a session, a tenant's or the operator's, carries its ports and held against every attempt of the review; ports of one's own making reach their own stores only; the configuration of the interface holds no operator; who a request acts for carries its ports. The follow-ups are the first two steps of unit 003-06: code of the product is compiled on no condition, and the handlers see no ports |
| [003-06](./06-work-that-does-not-grow.md) | The work of a statement does not grow | Ready |
| [003-07](./07-pointer-answers-and-the-key.md) | A pointer that cannot be read; two answers; the development key | Not started |

The state of a unit is one of: *Not started*, *Ready*, *In review*,
*Approved*. *Ready* means that the unit before it is approved: it is in
work from the moment the owner hands it over. The architect changes the
state, with the outcome of each review.

## What holds for every unit

1. **The RFC is the authority.** Where this handoff and the RFC disagree,
   the RFC is right, and the disagreement is a question.
2. **One unit at a time**, in the order of the table, started when the
   owner says so and the unit before it is approved.
3. **Change only what the unit names.** A defect that you meet outside
   it is a line in the review request, not a change.
4. **Never switch a check off**, and never make one weaker to get a
   change through. Where a lint, a test or a gate stands in the way,
   that is a finding or a question.
5. **Every check that a unit adds is shown to fail.** Put the defect
   that it guards against back, see the check fail *for the reason that
   the unit names*, and restore the file. The review request says which
   defect, which check, with which words it failed, and that the file is
   as it was. The reading of unit 001-01 handed in a patch for most of
   these defects; your review request and your file for the architect
   name them. Use them, and write the ones that are missing.
6. **Each unit corrects the sentences that it makes untrue.** When this
   RFC was proposed, notes were added to the design and requirement
   pages that say "has no test yet" or "is not checked". The unit that
   adds the test removes the note, and its review request lists the
   sentences that it changed. Nobody but the architect changes a
   sentence of the RFC or of a decision record.
7. **No released migration changes**, and no version of a schema that
   was released. The `release` check holds both.
8. **Heavy commands go through the guard.** The gates call it
   themselves; see the page *Development* in the book.
9. **Nothing is deployed**, no account is signed in to, and nothing is
   installed outside the working copy.
10. **Report what was run and what was not.** A step that failed is a
    result to write down.

## When to stop and ask

Stop the part of the work that is affected, and ask the architect, when:

- a sentence of the RFC, the handoff or the book cannot be true together
  with another one, or with the code;
- doing what a unit says would need a change that the unit does not
  name — in particular a change to what a use case does, to a statement
  that the unit does not list, or to an answer of the interface;
- a check that the unit adds cannot be made to fail for the reason that
  the unit names;
- a gate fails on a clean copy of `main`;
- something looks like a problem of security. Describe it to the
  architect and nowhere else.

Go on with what does not depend on the answer.
