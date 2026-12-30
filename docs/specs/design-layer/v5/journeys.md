# design-layer: acceptance journeys (feature, v5)

## J1 A theme author sets a brand

1. In a crate of their own, set spacing, headings and corners and derive the rest (`DSL-001`, `DSL-003`).
2. Apply it to a `Kit`: a grid, a form and a chart show the new distances and corners, and Rune's fields and checkboxes
   show the same edges and corners (`DSL-002`, `DSL-010`).
3. Change the family of the headings in one place: every heading follows (`DSL-005`).
4. Change only `space.section`: sections move apart, buttons stay as they are (`DSL-004`).
5. Change only `space.related` from 8 to 12: in every toolbar, legend and inspector the controls move apart; icons keep
   their distance to their labels (`DSL-015`, `DSL-016`).
6. Take a `Kit` with other colors and nothing else: distances, small text and rows are those of the neutral `Kit`
   (`DSL-019`).

## J2 A user reads the dark appearance

1. With the neutral dark `Kit`, the edge of an empty field and of an unchecked box has at least 3 to 1, quiet text at
   least 4.5 to 1, measured on the page and on a card (`DSL-006`).

## J3 A user chooses a density

1. Without a choice the density is `Regular`. Select a row, scroll, and switch from `Compact` to `Comfortable` with `with_density`: rows get higher and distances larger;
   the row stays selected and in view (`DSL-012`).
2. On a touch screen every button can be hit at 44 points (`DSL-007`).
3. With reduced motion, a panel opens without movement (`DSL-009`).
4. Read a two-line caption on a chart with the neutral `Kit`: 12 points on lines of 16 (`DSL-017`).
5. Look at a dashboard: handle, maximize button and close button stand in the header without an edge, apart from
   the title and each other; under the
   pointer they get a fill, by keyboard a ring, and a screen reader names them as before (`DSL-018`).

## J4 A host lays out a page

1. Ask for the class of the widths 500, 640, 900 and 1400: `Narrow`, `Small`, `Medium`, `Wide` (`DSL-008`).

## J5 A contributor writes a number

1. Write `.gap(7.0)` in a view or on a page of the gallery: `cargo xtask fitness` names the file and line (`DSL-011`).
2. Add a field without an entry in the contract document: the check of the contract fails (`DSL-013`).

## J6 A host takes the look with one call

1. Draw with `Design::look(Kit::neutral(false))`: headings, distances, edges of fields and filled checked boxes are those of the
   gallery (`DSL-020`, `DSL-021`).
2. Do the same with `color_theme("tokyo-night")`: the colors of the theme stay, the look is the same (`DSL-021`).
3. The system asks for more contrast: the host passes `kit.increased_contrast()`, and every line gets stronger (`DSL-021`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `DSL-001` to `DSL-010`, `DSL-012`, `DSL-014`, `DSL-017`, `DSL-019` to `DSL-021` | test | J1 to J4, J6, `tests/design_layer.rs` |
| `DSL-011` | test | J5, `xtask/tests/no_literal_size.rs` |
| `DSL-013` | test | J5, the check of the token contract and the stories |
| `DSL-015`, `DSL-016` | test | J1, the measure of separate controls in `tests/design_layer.rs`; purposes also by review |
| `DSL-018` | test | J3, `tests/design_layer.rs` |
