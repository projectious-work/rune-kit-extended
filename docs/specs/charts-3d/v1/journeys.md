# charts-3d: acceptance journeys (feature, v1)

## J1 Read a surface

1. Turn the surface and press its top: a ring and three numbers show (`C3D-001`, `C3D-010`, `C3D-011`).
2. Find the same value in the list with the keys (`C3D-011`).

## J2 Points

1. Show two series with a missing value: the list counts it (`C3D-002`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `C3D-001`, `C3D-002`, `C3D-003`, `C3D-004` | test | Unit tests of the module `chart` |
| `C3D-010` | test | `tests/gpu.rs` with pictures |
| `C3D-011` | test | `tests/views.rs`, J1 |
| `C3D-012` | test | `tests/gallery.rs` with pictures |
