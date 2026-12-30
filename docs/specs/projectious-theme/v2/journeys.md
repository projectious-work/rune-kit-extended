# projectious-theme: acceptance journeys (feature, v2)

Each journey is observable; the cited requirements make it testable.

## J1 A developer offers the theme

1. Add the feature `theme-projectious` as the documentation shows: the program builds, and `cargo tree` holds one theme and
   one Rune (`PTH-001`, `PTH-003`, `PTH-015`).
2. Give `FONTS` to the application and `kit_theme` to the window: grid, chart and plan have the fonts, distances and series
   colors of the brand, and weekends in a plan are darker than working days in Light (`PTH-005` to `PTH-007`, `PTH-010`,
   `PTH-016`).
3. Change to the neutral look and back while a row is selected: the row stays selected, and the fonts change as well
   (`PTH-011`, `PTH-015`).
4. Remove the feature: `cargo tree` holds no theme (`PTH-002`).

## J2 A user needs more contrast

1. Turn on increased contrast in the system: edges and quiet text get stronger, the series colors stay (`PTH-009`).
2. Read every label in Light, Navy Dark and Deep Dark (`PTH-012`).

## J3 The brand changes

1. Update the theme to a release with another accent and other distances: the tests pass without a changed number, and the
   components follow (`PTH-004`, `PTH-013`).
2. Compare the pictures of the stories in the three appearances (`PTH-014`).
3. A token group that the theme has no values for follows the new `Kit`. Add a token group to the library without an entry in
   `groups`: a test fails (`PTH-008`).

## Verification

A requirement stands at the first journey that shows it.

| Requirements | Method | Proof |
|---|---|---|
| `PTH-001`, `PTH-002`, `PTH-003`, `PTH-005`, `PTH-006`, `PTH-007`, `PTH-010`, `PTH-011`, `PTH-015`, `PTH-016`, `PTH-017`, `PTH-018` | test | journey J1 |
| `PTH-009`, `PTH-012` | test | journey J2 |
| `PTH-004`, `PTH-008`, `PTH-013`, `PTH-014` | test | journey J3 |
