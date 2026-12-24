# design-layer: acceptance journeys (feature, v2)

## J1 A theme author sets a brand

1. In a crate of their own, set spacing, headings and corners and derive the rest (`DSL-001`, `DSL-003`).
2. Apply it to a `Kit`: a grid, a form and a chart show the new distances and corners, and Rune's fields and checkboxes
   show the same edges and corners (`DSL-002`, `DSL-010`).
3. Change the family of the headings in one place: every heading follows (`DSL-005`).
4. Change only `space.section`: sections move apart, buttons stay as they are (`DSL-004`).

## J2 A user reads the dark appearance

1. With the neutral dark `Kit`, the edge of an empty field and of an unchecked box has at least 3 to 1, quiet text at
   least 4.5 to 1, measured on the page and on a card (`DSL-006`).

## J3 A user chooses a density

1. Select a row, scroll, and switch from `Compact` to `Comfortable` with `with_density`: rows get higher and distances larger;
   the row stays selected and in view (`DSL-012`).
2. On a touch screen every button can be hit at 44 points (`DSL-007`).
3. With reduced motion, a panel opens without movement (`DSL-009`).

## J4 A host lays out a page

1. Ask for the class of the widths 500, 640, 900 and 1400: `Narrow`, `Small`, `Medium`, `Wide` (`DSL-008`).

## J5 A contributor writes a number

1. Write `.gap(7.0)` in a view: `cargo xtask fitness` names the file and line (`DSL-011`).
2. Add a field without an entry in the contract document: the check of the contract fails (`DSL-013`).
