# charts-3d: acceptance journeys (feature, v1)

## J1 Read a surface

1. Turn the surface and press its top: a ring and three numbers show (`CHT-001`, `CHT-010`, `CHT-011`).
2. Find the same value in the list with the keys (`CHT-011`).

## J2 Points

1. Show two series with a missing value: the list counts it (`CHT-002`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CHT-001`, `CHT-002`, `CHT-003`, `CHT-004` | test | Unit tests of the module `chart` |
| `CHT-010` | test | `tests/gpu.rs` with pictures |
| `CHT-011` | test | `tests/views.rs`, J1 |
| `CHT-012` | test | `tests/gallery.rs` with pictures |
