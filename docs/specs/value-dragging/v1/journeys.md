# value-dragging: journeys (feature, v1)

- **J1 Plan.** A lead drags the bar of a quarter until the year fits, looks at the table, and takes one step back.
- **J2 Target.** A manager moves the target of a goal with Alt, Shift and the arrow keys.
- **J3 On the way.** A planner taps a warehouse on the phone, pulls its handle to another town, and scrolls on.
- **J4 Refused.** An application allows no value above the budget. The bar goes back when the user lets go.

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `DRV-001` to `DRV-008` | test | `tests/value_dragging.rs` |
| `DRV-010` to `DRV-014` | test | Unit tests of `src/model/chart/moves.rs` |
| `DRV-020` to `DRV-025` | test | Unit tests of `src/view/charts/state/moving.rs` |
| `DRV-030` to `DRV-032` | test | `tests/value_dragging.rs`, `tests/gallery_dragging.rs` |
| `DRV-040` to `DRV-044` | test | Unit tests of `src/view/charts/special/rail.rs`, `tests/value_dragging.rs` |
| `DRV-050` to `DRV-052` | test | `tests/value_dragging.rs` |
| `DRV-060` | test | `tests/value_dragging.rs` |
| `DRV-006`, `DRV-032`, `DRV-042` | inspection | Pictures of `tests/gallery_dragging.rs` |
| `DRV-002`, `DRV-012`, `DRV-030` | demonstration | The pages with charts and the page `maps` of the gallery |
