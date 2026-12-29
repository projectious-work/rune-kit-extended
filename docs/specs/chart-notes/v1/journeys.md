# chart-notes: journeys (feature, v1)

- **J1 Campaign.** A lead goes to a peak with the arrow keys, writes why it happened, and a colleague reads it later.
- **J2 Direction.** An analyst sees that requests rise by the trend, and that last week is above the running mean.
- **J3 Regions.** A lead compares a large and two small regions since a day of their choice.

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `NOT-001` to `NOT-005` | test | Unit tests of `trend.rs` |
| `NOT-010` to `NOT-015` | test | `tests/chart_tools.rs` |
| `NOT-020` to `NOT-023` | test | `tests/chart_tools.rs`, unit tests of `index.rs` |
| `NOT-003`, `NOT-014` | inspection | Pictures of `tests/chart_forms.rs` and `tests/chart_tools.rs` |
| `NOT-001`, `NOT-010`, `NOT-020` | demonstration | The page `trends` of the gallery |
| `NOT-030` | inspection | `src/view/charts/notes.rs` passes the text to Rune's plain text only |
