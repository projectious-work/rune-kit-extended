# point-charts: journeys (feature, v1)

- **J1 Costs.** A lead sees what a year costs, goes through the parts with the arrow keys and opens the table for the small ones.
- **J2 Change.** A lead sees which of seven cities rose and fell, and hears the change of each.
- **J3 Projects.** A person compares projects by effort, gain and budget.

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `PTC-001`, `PTC-002` | test | `tests/chart_forms.rs` |
| `PTC-010` to `PTC-015` | test | `tests/chart_whole.rs`, unit tests of `parts.rs` and `donut.rs` |
| `PTC-020` | test | `tests/chart_whole.rs` |
| `PTC-030` to `PTC-035` | test | `tests/chart_whole.rs`, unit test of `slope.rs` |
| `PTC-040`, `PTC-041` | test | `tests/chart_whole.rs` |
| `PTC-042` | inspection | Pictures of `tests/chart_whole.rs` |
| `PTC-010`, `PTC-030` | demonstration | The page `compare` of the gallery |
| `PTC-050` | test | Unit test of `parts.rs`; the check of the lines is the same rule |
