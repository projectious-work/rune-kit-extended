# particles: acceptance journeys (feature, v1)

## J1 Light a torch

1. Let a flame flow from a torch that moves: it forms a trail without gaps, at 30 and at 120 frames each second
   (`PTC-001`, `PTC-003`, `PTC-004`).

## J2 Break a crystal

1. Collect a crystal: splinters fly to all sides, slow down and fade (`PTC-002`, `PTC-003`).
2. Repeat the round: the same splinters fly (`PTC-005`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `PTC-001`, `PTC-002`, `PTC-003`, `PTC-004`, `PTC-005`, `PTC-006`, `PTC-007` | test | Unit tests of the module `particles` |
| `PTC-003`, `PTC-004` | demonstration | The page Cave of `scene-gallery` |
