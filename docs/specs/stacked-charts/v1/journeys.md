# stacked-charts: journeys (feature, v1)

- **J1 Revenue.** A lead sees revenue by channel per quarter, hides a channel and sees the stack close, then changes to shares.
- **J2 Ranking.** A person reads teams with long names from top to bottom, goes down with the arrow key and hears each value.

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `STK-001` to `STK-006` | test | `tests/chart_forms.rs`, unit tests of `stack.rs` |
| `STK-010` to `STK-013` | test | `tests/chart_forms.rs` |
| `STK-020` | inspection | Pictures of `tests/chart_forms.rs` |
| `STK-001`, `STK-010` | demonstration | The page `compare` of the gallery |
| `STK-030` | test | `tests/chart_forms.rs`: series of any numbers in every form |
