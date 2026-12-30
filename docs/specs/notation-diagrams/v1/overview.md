# notation-diagrams: overview (feature, v1)

Non-normative. Requirements (`NDG-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users read commutative diagrams and proofs as in a printed book, and explore them part by part (F-144).

## Scope and non-goals

1. **Commutative diagrams** (`model.drawing`): objects on a grid, arrows with their usual signs, arrows between arrows, one way
   that stands out.
2. **Proof trees** (`model.drawing`): natural deduction, sequent calculus and typing rules, with the names of the rules.
3. **Formulas in drawings:** the pen of `drawings@v1` sets texts with formulas, for all kinds of drawings.

**Non-goals:** checking whether a diagram commutes or a proof is right, reading the text of LaTeX packages, editing by
dragging, proofs in the style of Fitch, string diagrams.

## Success criteria

- An author gives rows, columns and labels, and needs no numbers for distances.
- A proof of any shape is readable without places from the application.

## Assumptions and dependencies

- Pen, zoom, keys and export are those of `drawings@v1`, formulas those of `math-typesetting@v1`.

## Decisions and alternatives

- **Patterns from the manuals of tikz-cd, bussproofs and ebproof:** the signs of arrows, labels beside the middle of an arrow, a
  conclusion in the middle below its premises. Only the patterns were taken, no code and no picture.
- **Looks are named by their meaning,** such as `mono` and `epi`, so that a voice can say them.
- **The application gives the grid:** the places in a diagram carry meaning, which an automatic arrangement would lose.
- **A proof is a list of steps with identities, not a nested tree:** each step can be selected, and depth cannot exhaust the
  memory of the program.

## Risks

| Risk | Level | Response |
|---|---|---|
| Labels cover each other in a dense diagram | low | Each looks for a free place; the application can choose the side |

## Open points

None.

## Release and rollback

Both kinds stand behind the Cargo feature `drawings`, formulas in them behind `math`. Both are off by default. They are taken back by a
release without them; no stored data depend on them.
