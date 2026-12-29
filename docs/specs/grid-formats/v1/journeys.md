# grid-formats: acceptance journeys (feature, v1)

## J1 Read formats

1. Show amounts with a bar and days with a scale: the largest value has the longest bar and the strongest color, an
   empty cell has none (`GRF-001` to `GRF-003`, `GRF-010`).
2. Mark amounts from 20: a sign stands beside them, and a screen reader says *Too much* (`GRF-004`).

## J2 Keep the overview

1. Put a title above two columns and move another one between them: the title stands above both runs (`GRF-011`).
2. Pin a row and scroll: it stays, and sideways it moves along. Unpin it (`GRF-012`).
3. Name an unknown column: an error, and the groups stay (`GRF-013`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `GRF-001` to `GRF-004` | test | J1, `src/model/grid/formats.rs` |
| `GRF-010` to `GRF-013` | test | J1 and J2, `tests/table_cells.rs` |
