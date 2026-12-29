# band-charts: journeys (feature, v1)

- **J1 Forecast.** A planner sees orders and, for the next weeks, the range in which they are likely to be.
- **J2 Plan.** A lead sees when revenue was above and below plan, and reads by how much.
- **J3 Measurement.** An engineer compares versions and sees that two of them do not differ for sure.

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `BND-001` to `BND-005` | test | `tests/chart_forms.rs`, unit tests of `trend.rs` |
| `BND-010` to `BND-012` | test | `tests/chart_forms.rs` |
| `BND-020` | test | `tests/chart_forms.rs` |
| `BND-021` | inspection | Pictures of `tests/chart_forms.rs` |
| `BND-001`, `BND-010`, `BND-020` | demonstration | The page `trends` of the gallery |
| `BND-030` | test | `tests/chart_forms.rs`: bands and ranges of any numbers |
