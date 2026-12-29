# scene-tools: acceptance journeys (feature, v1)

## J1 Work on a scene

1. Move a desk along one arrow; the host accepts (`SCL-001`).
2. Measure two desks, with the pointer and with the keys (`SCL-020`, `SCL-021`), then cut the hall and press what is behind the cut (`SCL-010`).

## J2 Open a model

1. Read a model and show its bodies (`SCL-030`); read broken, huge and unsupported ones (`SCL-031` to `SCL-033`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `SCL-001`, `SCL-010`, `SCL-020`, `SCL-021` | test | Unit tests of the tools, `tests/views.rs` |
| `SCL-030`, `SCL-031`, `SCL-032`, `SCL-033` | test | `tests/hostile.rs` |
