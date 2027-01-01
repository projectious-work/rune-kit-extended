# charts-3d: acceptance journeys (feature, v1)

## J1 Read a surface

1. Turn the surface and press its top: a ring and three numbers show (`CTD-001`, `CTD-010`, `CTD-011`).
2. Find the same value in the list with the keys (`CTD-011`).

## J2 Points

1. Show two series with a missing value: the list counts it (`CTD-002`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CTD-001`, `CTD-002`, `CTD-003`, `CTD-004` | test | Unit tests of the module `chart` |
| `CTD-010` | test | `tests/gpu.rs` with pictures, unit test of the legend |
| `CTD-011` | test | `tests/views.rs`, J1 |
| `CTD-012` | test | `tests/gallery.rs` with pictures |
