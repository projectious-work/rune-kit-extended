# table-columns: acceptance journeys (feature, v1)

## RJ1 Read the table of a chart

1. The user shows the table in the place of a chart with long names (`TCW-001`, `TCW-003`).
2. They rest the pointer on a shortened name and read all of it (`TCW-002`).
3. They pull the edge of the first column until the names fit (`TCW-010`, `TCW-014`).
4. They press the edge twice; the column is as before (`TCW-011`).

## RJ2 Change a column with the keys

1. The user gets to the edge with Tab and moves it with Left and Right (`TCW-012`, `TCW-013`).

## RJ3 More room for names

1. In the resources the user pulls the edge beside the names; the weeks give the room (`TCW-014`, `TCW-020`).
2. They make the window narrow; some weeks stay in view (`TCW-015`).

## RJ4 Fold a pivot

1. The user makes one column of values wider and folds a member before it; the column keeps its width (`TCW-021`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `TCW-001`, `TCW-003`, `TCW-022` | test | `tests/table_columns.rs` opens every page of the gallery at three widths |
| `TCW-001`, `TCW-002` | test | `tests/hierarchy_charts.rs`, `tests/pivot_tables.rs` |
| `TCW-004`, `TCW-005` | test | `tests/table_columns.rs`; the fade is looked at in its pictures |
| `TCW-021` | test | `tests/pivot_tables.rs` |
| `TCW-010` to `TCW-012`, `TCW-020` | test | `tests/table_columns.rs` |
| `TCW-011`, `TCW-014`, `TCW-015` | test | the unit tests of `src/view/patterns/columns.rs` |
| `TCW-013`, `TCW-016` | inspection | the code of the edge and of the stories |
