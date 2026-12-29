# gauge-charts: acceptance journeys (feature, v1)

## J1 Read a goal

1. Show a gauge with 72 of 100 and a target of 85: the number and its band stand in the middle (`GAC-002`, `GAC-004`).
2. Press T: the table shows value, target and share (`GAC-005`, `GAC-050`).

## J2 Follow the stages

1. Show a funnel with five stages; press Down: the readout shows value and both shares (`GAC-011`).

## J3 Compare profiles

1. Show a radar with three series, one with a missing value: its outline has a gap (`GAC-022`).
2. Press a name in the legend: the series is gone, and the keyboard skips it (`GAC-023`).

## J4 Refused data

1. Two axes, a scale without width and falling bands are errors (`GAC-001`, `GAC-020`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `GAC-001` to `GAC-005` | test | J1, J4, model tests |
| `GAC-010` to `GAC-012` | test | J2, model tests |
| `GAC-020` to `GAC-023` | test | J3, J4, model tests |
| `GAC-050` to `GAC-056` | test | `tests/special_charts.rs` |
| `GAC-053`, `GAC-056` | demonstration | The page `goals-and-stages` of the gallery |
| `GAC-060`, `GAC-061`, `GAC-070` | test | Tests with odd data and the limits |
