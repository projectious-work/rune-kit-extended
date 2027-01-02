# particles: acceptance journeys (feature, v1)

## J1 Light a torch

1. Let a flame flow from a torch that moves: it forms a trail without gaps, at 30 and at 120 frames each second
   (`SPK-001`, `SPK-003`, `SPK-004`).

## J2 Break a crystal

1. Collect a crystal: splinters fly to all sides, slow down and fade (`SPK-002`, `SPK-003`).
2. Repeat the round: the same splinters fly (`SPK-005`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `SPK-001`, `SPK-002`, `SPK-003`, `SPK-004`, `SPK-005`, `SPK-006`, `SPK-007` | test | Unit tests of the module `particles` |
| `SPK-003`, `SPK-004` | demonstration | The page Cave of `scene-gallery` |
| `SPK-001` | test | Times: `crates/sim/tests/times.rs`, results in `docs/performance.md` |
