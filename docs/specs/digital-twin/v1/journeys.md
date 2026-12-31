# digital-twin: acceptance journeys (feature, v1)

## J1 Find the broken machine

1. Look at the scene: one machine is red; the table says broken (`DTW-001`, `DTW-004`).
2. Choose it in the scene; table, chart and plan show it (`DTW-002`). Repair it (`DTW-003`).

## J2 Narrow window

1. At 390 points, change between table, chart and plan (`DTW-010`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `DTW-001`, `DTW-002`, `DTW-003` | test | `tests/gallery.rs`, J1 |
| `DTW-004` | inspection | Pictures of the page; words in the table |
| `DTW-010` | test | `tests/gallery.rs` with pictures |
