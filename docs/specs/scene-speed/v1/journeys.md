# scene-speed: acceptance journeys (feature, v1)

## J1 A large hall

1. Show 100,000 objects and turn the camera: the picture follows at the pace of the screen (`SPD-012`).
2. Move a few of them by `change` and many by `set_poses`: they are where they belong (`SPD-001`, `SPD-003`).
3. Go closer and away: no form changes visibly (`SPD-010`, `SPD-013`).

## J2 Measure

1. Run `scripts/scene-gallery.sh speed` and read the table (`SPD-030`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `SPD-001`, `SPD-003`, `SPD-004` | test | `tests/gpu.rs` with a software driver, unit tests of `solid/history.rs` |
| `SPD-002`, `SPD-003`, `SPD-004` | test | `draw/flat/tests.rs` |
| `SPD-010`, `SPD-011`, `SPD-012` | test | Unit tests of `draw/bodies.rs`, `solid/shapes.rs` and `solid/mesh.rs` |
| `SPD-012`, `SPD-013` | test | Unit tests of `draw/clouds.rs`, `tests/gpu.rs` |
| `SPD-020` | test | Unit tests of `solid/tree.rs` and `solid/pick.rs` |
| `SPD-030`, `SPD-031` | demonstration | Results in `docs/performance.md` |
| Quality | measuring | On the Mac with `scripts/scene-gallery.sh speed`; open |
