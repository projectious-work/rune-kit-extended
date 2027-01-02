# physics: acceptance journeys (feature, v2)

## J1 A ball in a room

1. A ball falls and rests on the floor (`PHY-001`). It passes a zone, which reports it twice (`PHY-003`).
2. The floor is removed, and the ball falls on (`PHY-004`).

## J2 Search

1. A ray meets the nearer of two balls; a shape finds what it touches (`PHY-010`).
2. A search leaves out the searcher and finds only its layers (`PHY-012`).

## J3 A lift and a shot

1. A platform lifts a box; a fast ball stops at a thin wall (`PHY-011`).

## J4 A yard

1. Walk to the car, over stairs and through a door that closes by itself (`PHY-040`, `PHY-041`, `PHY-050`, `PHY-051`).
2. Drive over a bridge of planks and into a wall whose mortar breaks (`PHY-042`, `PHY-060`, `PHY-061`).
3. Go back in time and drive another way (`PHY-032`).

## J5 A world from elsewhere

1. Store a world, read it on another computer and go on: every step is equal (`PHY-035`). Break its lists: each is
   refused (`PHY-036`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `PHY-001`, `PHY-002`, `PHY-003`, `PHY-004`, `PHY-010`, `PHY-011`, `PHY-020`, `PHY-030` | test | `tests/physics.rs`, J1 to J3 |
| `PHY-005`, `PHY-006`, `PHY-007`, `PHY-012`, `PHY-021`, `PHY-032`, `PHY-034`, `PHY-040`, `PHY-041`, `PHY-042`, `PHY-043`, `PHY-050`, `PHY-051`, `PHY-052`, `PHY-060`, `PHY-061` | test | `tests/machines.rs` |
| `PHY-033` | test | `tests/machines.rs` with `physics-threads` |
| `PHY-035`, `PHY-036` | test | `tests/machines.rs` with `serde`, J5 |
| `PHY-040`, `PHY-050`, `PHY-060` | demonstration | J4: page *Playground* of the example `scene-gallery`, test `stg041` |
| `PHY-031` | analysis | `cargo tree` without the options |
