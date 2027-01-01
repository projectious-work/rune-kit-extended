# pathfinding: acceptance journeys (feature, v1)

## J1 Send a figure somewhere

1. Press a place behind a wall: the figure walks around the corner and never touches it (`NAV-020`, `NAV-021`).
2. Press a place in the rock: it walks to the nearest free place, or stays (`NAV-003`).

## J2 Be followed

1. Two ghosts follow the player, each on its cheapest way, from one shared field (`NAV-010`, `NAV-011`).

## J3 Walk over ground with heights

1. A walker goes up a ramp and steps, not up a wall, and avoids water if a bridge is near (`NAV-022`, `NAV-023`, `NAV-024`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `NAV-001`, `NAV-002`, `NAV-003`, `NAV-004`, `NAV-010`, `NAV-011`, `NAV-027` | test | Unit tests of the module `navigation`; `NAV-001` compares random worlds with a plain search |
| `NAV-020`, `NAV-021`, `NAV-022`, `NAV-023`, `NAV-024`, `NAV-025`, `NAV-026` | test | `crates/sim/tests/navigation.rs` |
| `NAV-020` | demonstration | The page Cave of `scene-gallery` |
