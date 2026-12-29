# token-contract-and-stories: acceptance journeys (feature, v2)

## J1 A theme author restyles a grid

1. Read `docs/token-contract.md`: the section `## GridTokens` has a row for `focus` with all seven cells
   (`TCS-010`, `TCS-011`).
2. In a crate outside this repository, write
   `kit.with_ext(GridTokens { focus: other, ..GridTokens::derive(&kit) })` (`TCS-005`).
3. `kit.ext::<GridTokens>().focus` is `other`; every other field equals the derived one (`TCS-004`).
4. Without `with_ext`, change `c.border_focus` of the base `Kit`: `GridTokens::focus`, `ChartTokens::selection`,
   `PlanningTokens::preview` and `GraphTokens::highlight` follow, and no other field changes (`TCS-003`, `TCS-007`).

## J2 The neutral look is legible

1. For neutral light and dark, compute the contrast of every field as `contrast` says: each meets its role
   (`TCS-006`).
2. The only literal colors in `src/view/tokens*` are the eight of `series_colors` (`TCS-008`).
3. Read `ChartTokens::series` for neutral light and dark: the accent, then the four colors of the appearance (`TCS-020`).
4. Compute the distances of `series_distance` for every pair: none is below its limit (`TCS-021`, `TCS-022`).
5. Change `c.warning.icon` of the `Kit`: no series color changes, while notes and reference lines follow. Change
   `c.text_accent`: only the first series follows (`TCS-007`, `TCS-020`).

## J3 A theme gallery shows the stories

1. Build with `stories` and `data-grid` only: the list holds `tokens.patterns.default` and
   `tokens.grid.default`, because `data-grid` enables `patterns`; of the specimens, only these two (`TCS-002`,
   `TCS-014`, `TCS-016`).
2. Build with all features: six specimens in the order of `specimen.ids`; every `id` matches the pattern and
   none occurs twice (`TCS-015`).
3. Draw every story in neutral light, neutral dark and the test `Kit`: the tree holds the role and name of
   `expected` (`TCS-013`, `TCS-017`).
4. Override `GridTokens::focus`: the swatch `tokens.grid.default/focus/swatch` has the new color, and the swatches of
   the other rows are unchanged (`TCS-018`).
5. Draw a story twice: both pictures are equal byte for byte (`TCS-019`).

## J4 The gate notices a gap

Each step starts from a copy that passes, checked with
`cargo xtask fitness --root <copy> token-contract-complete` (`TCS-012`).

1. Add `pub blink: Color` to `GridTokens` only: `GridTokens.blink has no row`, exit 1.
2. Remove the row of `focus`: `GridTokens.focus has no row`.
3. Add a row `blink` to the document only: `GridTokens.blink is no public field`, with its line.
4. Copy the row of `focus`: `GridTokens.focus has a second row`. Empty its purpose: `has an empty cell`.
5. Remove the heading `## GridTokens`: the section is missing.
6. Add a private field: no violation.

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `TCS-003`, `TCS-004`, `TCS-005`, `TCS-007`, `TCS-010`, `TCS-011` | test | journey J1 |
| `TCS-006`, `TCS-020`, `TCS-021`, `TCS-022` | test | journey J2 |
| `TCS-008` | inspection | journey J2, step 2 |
| `TCS-002`, `TCS-013`, `TCS-014`, `TCS-015`, `TCS-016`, `TCS-017`, `TCS-018`, `TCS-019` | test | journey J3 |
| `TCS-012` | test | journey J4 |
| `TCS-001` | test | a test compares fields and types with the catalog |
