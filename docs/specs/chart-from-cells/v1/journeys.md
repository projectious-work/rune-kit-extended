# chart-from-cells: acceptance journeys (feature, v1)

## J1 Make a chart

1. Select names and two columns of numbers and press *Chart*: two series over the names, with a title (`CFC-001`,
   `CFC-010`).
2. Select numbers alone: the first column of the table names them (`CFC-002`). Select three numbers of one row: three
   bars with the titles of the columns (`CFC-004`).
3. Select words alone, and more than 1,000 rows: a reason instead of a chart (`CFC-003`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CFC-001` to `CFC-004` | test | J1, `src/model/grid/cell_chart.rs` |
| `CFC-010` | test | J1, `tests/table_cells.rs` |
