# pathfinding: acceptance journeys (feature, v1)

## J1 Send a figure somewhere

1. Press a place behind a wall: the figure walks around the corner and never touches it (`WAY-020`, `WAY-021`).
2. Press a place in the rock: it walks to the nearest free place, or stays (`WAY-003`).

## J2 Be followed

1. Two ghosts follow the player, each on its cheapest way, from one shared field (`WAY-010`, `WAY-011`).

## J3 Walk over ground with heights

1. A walker goes up a ramp and steps, not up a wall, and avoids water if a bridge is near (`WAY-022`, `WAY-023`, `WAY-024`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `WAY-001`, `WAY-002`, `WAY-003`, `WAY-004`, `WAY-010`, `WAY-011`, `WAY-027` | test | Unit tests of the module `navigation`; `WAY-001` compares random worlds with a plain search |
| `WAY-020`, `WAY-021`, `WAY-022`, `WAY-023`, `WAY-024`, `WAY-025`, `WAY-026` | test | `crates/sim/tests/navigation.rs` |
| `WAY-020` | demonstration | The page Cave of `scene-gallery` |
| `WAY-001`, `WAY-020` | test | Times: `crates/sim/tests/times.rs`, results in `docs/performance.md` |
