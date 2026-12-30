# math-typesetting: acceptance journeys (feature, v1)

## J1 Read formulas

1. Open the page "Formulas": twelve formulas with their texts. Each looks as on a page with KaTeX (`MTH-002`).
2. Go through them with a screen reader: it says "x sub 1,2 equals fraction negative b plus or minus …" (`MTH-030`, `MTH-031`).
3. Make the window narrow: a wide formula scrolls in its card, and the page stays as wide as the window (`MTH-023`).

## J2 Read a text with formulas

1. Formulas stand on the line of the words, and the amounts "$5" and "$8" are amounts (`MTH-020`, `MTH-022`).
2. The formula with a missing brace stands there as it was written (`MTH-021`).

## J3 Write a formula

1. Write `\sqrt{2}` into the field: the root appears, and the words "square root of 2" below it.
2. Take away the last brace: the page says that a brace has no partner, and the root stays (`MTH-014`).
3. Press "Export" and choose SVG: the file holds curves (`MTH-040`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `MTH-001`, `MTH-006`, `MTH-007` | demonstration | Pictures of `tests/math_typesetting.rs`, page `formulas` of the gallery |
| `MTH-002` to `MTH-004`, `MTH-014`, `MTH-020` | test | `model::math::tests` |
| `MTH-005` | inspection | `ratex-katex-fonts`, compared byte for byte with the package `katex` 0.19.6 |
| `MTH-010` to `MTH-013` | test | `tests/hostile_math.rs` |
| `MTH-021` | test | `model::math::tests` for the parts, `tests/math_typesetting.rs` for the view |
| `MTH-022`, `MTH-023`, `MTH-030`, `MTH-031`, `MTH-041` | test | `tests/math_typesetting.rs`, J3 in `tests/gallery_formulas.rs` |
| `MTH-040` | test | `tests/drawings.rs` |
