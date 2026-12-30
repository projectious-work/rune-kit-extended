# xy-charts: acceptance journeys (feature, v1)

## J1 Plot a function

1. Write `2 sin(x) + x/3` in the field of the gallery: the curve follows each change (`XYC-010`, `XYC-020`).
2. Write `1/x`: two branches without a line between them (`XYC-011`, `XYC-012`).
3. Write `2 +`: the field says where the formula is wrong, and the last picture stays (`XYC-021`).

## J2 Look closer

1. Turn the wheel over a place: it stays below the pointer, and the curve is computed anew (`XYC-010`, `XYC-040`).
2. Drag, then press 0: all is shown again (`XYC-040`, `XYC-041`).

## J3 Compare measurement and law

1. Show measured points and a straight line: the readout gives the point, the function its value (`XYC-001`, `XYC-014`).

## J4 Read a current

1. Show a field as arrows, press V: the same field as streamlines (`XYC-050`, `XYC-052`).

## J5 Refused and odd data

1. A logarithmic axis that begins at zero, 10,001 vectors and a formula of 501 characters are errors (`XYC-022`, `XYC-030`, `XYC-070`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `XYC-001` to `XYC-004` | test | J3, model tests |
| `XYC-010` to `XYC-014` | test | J1, model tests of tracing |
| `XYC-020` to `XYC-022` | test | J1, J5, model tests, `tests/hostile_input.rs` |
| `XYC-030` to `XYC-032` | test | J5, model tests |
| `XYC-040` to `XYC-042` | test | J2, `tests/special_charts.rs` |
| `XYC-050` to `XYC-052` | test | J4, model tests |
| `XYC-060` to `XYC-063` | test | `tests/special_charts.rs` |
| `XYC-031`, `XYC-062`, `XYC-063` | demonstration | The page `functions` of the gallery |
| `XYC-070`, `XYC-071`, `XYC-080` | test | Tests with odd data and the limits |
