# calendar-heatmap: journeys (feature, v1)

- **J1 Shop.** An owner sees that Saturdays are strong and Sundays closed, and finds the weak weeks of the summer.
- **J2 Keyboard.** A person goes week by week with the arrow keys, hears weekday, date and value, and chooses a day.

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CAL-001`, `CAL-004` | test | Unit tests of `days.rs` |
| `CAL-002` | test | Unit test of `calendar.rs` for four ranges in four sizes |
| `CAL-003`, `CAL-005`, `CAL-008`, `CAL-010` | test | `tests/chart_whole.rs` |
| `CAL-006`, `CAL-007`, `CAL-012` | inspection | Pictures of `tests/chart_whole.rs` |
| `CAL-011` | test | The story `charts.calendar.days` |
| `CAL-002` | demonstration | The page `compare` of the gallery |
| `CAL-020` | test | Unit test of `days.rs` |
