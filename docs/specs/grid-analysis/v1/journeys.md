# grid-analysis: acceptance journeys (feature, v1)

## J1 Fold groups

1. Group by city. Click the chevron of *Bonn*: its rows are gone, its count and sum stay, one `CollapsedChanged`
   (`GRA-002` to `GRA-004`).
2. Sort, filter and replace the data: *Bonn* stays folded (`GRA-001`, `GRA-002`).
3. On the group row, Right opens and Left folds (`GRA-003`). A paste skips folded rows (`GRA-005`).

## J2 Group by control

1. Add *City*, then *Note* as groups in the column manager, move *Note* outward, remove it: one `ConfigChanged` each
   (`GRA-010`). A provider has no such control (`GRA-011`).

## J3 Totals

1. The band below the table names *Amount*, *sum* and `19.60`; a filter changes the sum; scrolling does not move the
   band; `totals(false)` removes it (`GRA-020`, `GRA-021`).

## J4 Undo and redo

1. Edit and accept; Ctrl+Z emits `Undo`; the proposal reverses the edit; after accepting it, Ctrl+Shift+Z redoes it
   (`GRA-030`, `GRA-032`, `GRA-034`, `GRA-035`).
2. The host changes the cell itself: undo names the cell and proposes nothing (`GRA-033`). Dropping the step reaches
   the older one. Above the limit the oldest step is gone (`GRA-031`).
