# physics: acceptance journeys (feature, v1)

## J1 A ball in a room

1. A ball falls and rests on the floor (`PHY-001`). It passes a zone, which reports it twice (`PHY-003`).
2. The floor is removed, and the ball falls on (`PHY-004`).

## J2 Search

1. A ray meets the nearer of two balls; a shape finds what it touches (`PHY-010`).

## J3 A lift and a shot

1. A platform lifts a box; a fast ball stops at a thin wall (`PHY-011`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `PHY-001`, `PHY-002`, `PHY-003`, `PHY-004`, `PHY-010`, `PHY-011`, `PHY-020`, `PHY-030` | test | `tests/physics.rs`, J1 to J3 |
| `PHY-031` | analysis | `cargo tree` without the options |
