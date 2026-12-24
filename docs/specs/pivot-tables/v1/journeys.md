# pivot-tables: acceptance journeys (feature, v1)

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

1. Move a field to columns by its button and back by dragging it; add a measure, change its aggregate, sort a field
   by it, remove it: one `LayoutChanged` each (`PVT-031` to `PVT-033`).
2. A change above a limit changes nothing and says why (`PVT-011`, `PVT-033`).

## J5 Copy

1. Ctrl+C copies the shown pivot; a member that begins with `=` is neutralized (`PVT-026`).
