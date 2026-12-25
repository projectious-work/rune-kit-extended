# delivery-charts: journeys (feature, v1)

- **J1 Sprint.** A team gives its sprint items with one item added and one removed. The burn-down shows remaining,
  ideal and scope; the added and removed work is visible; the report names a record with contradicting days.
- **J2 Flow.** A lead opens the cumulative flow, moves through the days with the arrow keys, hears the values,
  chooses a day with Enter, and reads the table after T.
- **J3 Speed.** A lead sees the cycle times with the 85th percentile named, and weekly throughput including a week
  in which nothing was finished.

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `DLV-001` to `DLV-007` | test | J1, model tests of the records |
| `DLV-010` to `DLV-013` | test | J1, model tests with values computed by hand |
| `DLV-020` to `DLV-022` | test | J2, model tests of the bands |
| `DLV-030` to `DLV-032` | test | J3, model tests |
| `DLV-040` to `DLV-044` | test | J1 to J3, view tests in light and dark |
| `DLV-050` | test | Model tests of the limits and errors |
| `DLV-022`, `DLV-040` | demonstration | The page `delivery` of the gallery |
