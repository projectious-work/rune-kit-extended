# distant-blocks: acceptance journeys (feature, v1)

## J1 A distant village

1. Houses are put into a grid and keep size and color (`DBL-001`, `DBL-002`, `DBL-004`); their inside costs nothing (`DBL-003`).
2. Farther away the grid becomes coarser (`DBL-005`). Clouds of points and glass are treated as specified (`DBL-006`).

## J2 Limits

1. Huge things are refused, and a thousand colors become few (`DBL-010`). Many triangles lie on top of each other (`DBL-011`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `DBL-001` to `DBL-006`, `DBL-010`, `DBL-011` | test | Unit tests of `crates/scene/src/blocks.rs` |
