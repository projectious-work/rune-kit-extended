# scene-tree: acceptance journeys (feature, v1)

## J1 A crane

1. Turn a crane: arm and hook go with it (`STG-001`). Find the hook by its path (`STG-003`).
2. Hand the load over from the truck to the hook: it does not jump (`STG-011`).

## J2 A figure gets into a car

1. Walk to the car and get in: the figure becomes a part of the car and goes with it (`STG-010`, `STG-012`).
2. Get out: the figure stands beside the car (`STG-011`). Go back in time: it walks again (`STG-032`).

## J3 A scene from a file

1. Store a branch and put it in twice (`STG-022`). Break its order and its numbers: each is refused (`STG-030`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `STG-001`, `STG-002`, `STG-003`, `STG-004`, `STG-005`, `STG-010`, `STG-011`, `STG-012`, `STG-013`, `STG-020`, `STG-021`, `STG-022`, `STG-031`, `STG-032` | test | `crates/sim/tests/tree.rs` |
| `STG-030` | test | `crates/sim/tests/tree.rs` with `serde`, J3 |
| `STG-010`, `STG-011` | demonstration | J2: page *Playground* of the example `scene-gallery`, test `stg041` |
