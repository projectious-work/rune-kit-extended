# distant-blocks: acceptance journeys (feature, v1)

## J1 A distant village

1. Houses are put into a grid and keep size and color (`VXL-001`, `VXL-002`, `VXL-004`); their inside costs nothing (`VXL-003`).
2. Farther away the grid becomes coarser (`VXL-005`). Clouds of points and glass are treated as specified (`VXL-006`).

## J2 Limits

1. Huge things are refused, and a thousand colors become few (`VXL-010`). Many triangles lie on top of each other (`VXL-011`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `VXL-001` to `VXL-006`, `VXL-010`, `VXL-011` | test | Unit tests of `crates/scene/src/blocks.rs` |
