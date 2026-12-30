# pivot-tables: acceptance journeys (feature, v3)

## J1 Read a pivot

1. Region on rows, year on columns, sum and mean of the amount: subtotals and grand totals match the rows; a
   combination without rows is empty; the mean of a total is the mean of its values (`PVT-005` to `PVT-008`,
   `PVT-020`, `PVT-025`).

## J2 Fold and move

1. Press the header of a region, then Enter on it: one `FoldChanged` each; numbers stay (`PVT-022`).
2. Arrows move the cursor, one `CursorChanged` each; the headers stay while the values scroll (`PVT-020`, `PVT-023`).

## J3 Drill

1. Enter on a total emits `Drill` with the identities of exactly its rows; a double press on a value does the same;
   an empty combination emits nothing (`PVT-024`).

## J4 Arrange the fields

1. Move a field to columns by its menu and back by dragging it; add a measure, choose the average for it, sort a field
   by it, remove it: one `LayoutChanged` each (`PVT-031` to `PVT-033`, `PVT-035`).
2. A change above a limit changes nothing and says why (`PVT-011`, `PVT-033`).
3. Hold a field over the upper and then the lower half of another one: its card floats with the pointer, and the bar changes its
   place. Escape puts everything back; a drop in the lower half puts the field below (`PVT-039`).
4. Open the menu of a field with Enter, choose "Remove" with the arrow keys and Enter: the focus is on the menu button of the field in
   the list of the other fields (`PVT-036`).
5. Fold the lists away and open them again with the same button (`PVT-037`).

## J6 Data from a stranger

1. Prepared texts of 50,000 characters stand as members of a field: the headers show their beginning and an ellipsis, and the window
   does not stop (`PVT-029`).
2. A stored layout with 257 filters is refused with `limit_exceeded`, and the old pivot stays (`PVT-013`).

## J5 Copy

1. Ctrl+C copies the shown pivot; a member that begins with `=` is neutralized (`PVT-026`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `PVT-001` to `PVT-010` | test | J1, model tests compared with an independent computation |
| `PVT-011` | test | J4 |
| `PVT-013` | test | J6, step 2 |
| `PVT-012` | analysis | Count of the steps of the algorithm in review |
| `PVT-020`, `PVT-021` | test | J1 and J2, view test with a large pivot |
| `PVT-022`, `PVT-023` | test | J2 |
| `PVT-024` | test | J3 |
| `PVT-025` | test | J1 |
| `PVT-026` | test | J5 |
| `PVT-027` | inspection | Review of texts and colors, and `cargo xtask fitness` |
| `PVT-028` | test | View test of the empty table |
| `PVT-029` | test | J6, step 1 |
| `PVT-030` to `PVT-034` | test | J4, model test of the stored form |
| `PVT-035` to `PVT-039` | test | J4 and J1, view tests with their numbers |
| `PVT-020`, `PVT-031`, `PVT-039` | demonstration | The page `pivot` of the gallery |
