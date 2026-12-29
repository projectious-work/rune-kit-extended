# range-overview: journeys (feature, v1)

- **J1 Two years.** An analyst sees visits of four months and the two years around them, drags the window to last summer and makes it narrower.
- **J2 Load.** An engineer zooms into a peak of the processor load and sees the memory of the same minutes.
- **J3 Keyboard.** A person reaches the left edge with Tab and widens the range with the arrow keys.

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `RNG-001` to `RNG-005` | test | `tests/chart_tools.rs` |
| `RNG-010`, `RNG-011` | test | `tests/chart_tools.rs` |
| `RNG-020` to `RNG-023` | test | `tests/chart_tools.rs` |
| `RNG-005`, `RNG-022` | inspection | Pictures of `tests/chart_tools.rs` |
| `RNG-001`, `RNG-020` | demonstration | The page `trends` of the gallery |
| `RNG-030` | inspection | `src/view/charts/state/feed.rs` lets go of the samples of the overview before it appends |
