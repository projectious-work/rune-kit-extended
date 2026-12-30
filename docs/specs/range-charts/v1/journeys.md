# range-charts: acceptance journeys (feature, v1)

## J1 Find the slow requests

1. Show the usual and the high duration of six requests: hollow and filled points on one scale, values at the right (`RGC-001`, `RGC-002`).
2. Press Down twice: the readout gives the second row with both values and their difference (`RGC-020`, `RGC-021`).
3. Press T: the table has the same rows (`RGC-020`).

## J2 Explain the picture

1. Show four charts with one row each, without a scale, on the same ends: their points can be compared (`RGC-007`).

## J3 See when machines stop

1. Show the stops of five machines over a day: many lines close together show the time of trouble (`RGC-010`).

## J4 Refused and odd data

1. A share of 1.5 and a scale without width are errors; a row with one value shows one point (`RGC-005`, `RGC-006`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `RGC-001` to `RGC-007` | test | J1, J2, J4, model tests |
| `RGC-010`, `RGC-011` | test | J3, model tests |
| `RGC-020` to `RGC-023` | test | `tests/special_charts.rs` |
| `RGC-002`, `RGC-007`, `RGC-022`, `RGC-023` | demonstration | The page `ranges` of the gallery |
| `RGC-030`, `RGC-031`, `RGC-040` | test | Tests with odd data and the limits |
