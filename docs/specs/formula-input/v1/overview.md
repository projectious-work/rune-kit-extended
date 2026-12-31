# formula-input: overview (feature, v1)

Non-normative. Requirements (`FOI-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users can write formulas in TeX and see them while they type (F-130).

## Scope and non-goals

1. **Input** (`view.math`, Cargo feature `math`): `FormulaInput` with field, preview, marked mistake and toolbar.
2. **Editors** (`view.editor`): a button in the Markdown and the block editor that writes or changes a formula.

**Non-goals:** editing within the drawn formula, own macros, handwriting, completing commands by a list, calculating.

## Success criteria

- A user writes a fraction, a root, a sum with limits and a matrix in the gallery without typing a backslash.
- The journeys run with the keyboard alone, and at a width of 360 points.

## Assumptions and dependencies

- Reading, drawing and reading out of formulas come from `math-typesetting`.
- How documents show formulas is part of `document-viewer` and `block-editor`.

## Decisions and alternatives

- **The preview keeps the last good formula.** An empty preview would flicker at each command that is half typed.
- **The mistake stands in the preview, not below the field**, so that the lines under it do not move with every key.
- **Tab goes to the next empty group.** It leaves the field as soon as there is none, so that nobody is caught.
- **Functions on text and selection.** Each button is a pure function that gives one change; tests need no window.
- **Buttons are called as the formula is read out**, so that a sign has one name in the whole library.

## Risks

| Risk | Level | Response |
|---|---|---|
| Reading a formula with each key is slow | low | Limits of `math-typesetting`, and 4,000 bytes here |
| A dollar sign elsewhere in the paragraph hides a formula | low | The button then writes a new one; nothing is lost |

## Open points

None.

## Release and rollback

Additive. It is taken back by a release without the input; formulas in documents stay text.
