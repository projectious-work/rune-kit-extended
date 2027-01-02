# lit-scenes: acceptance journeys (feature, v1)

## J1 Light a scene

1. Give a scene a floor with a picture and a box, then set `Lighting::new()`: the box casts a shadow (`LSC-010`, `LSC-030`).
2. Change to night with three lamps: each lights its surroundings (`LSC-020`, `LSC-032`).
3. Take the light away: the scene looks as before (`LSC-001`).

## J2 The courtyard

1. Open the page Courtyard of `scene-gallery`, and choose Day, Evening and Night (`LSC-023`).
2. Turn the camera: shadows stand still, and the pictures do not flicker (`LSC-012`, `LSC-031`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `LSC-001` | test, inspection | `tests/lit.rs`: a scene that lost its light equals one that never had any. The 14 pictures of `tests/gpu.rs` and `tests/gallery.rs` from before and after this change were compared once; no pixel differed |
| `LSC-002`, `LSC-010`, `LSC-011`, `LSC-012`, `LSC-013`, `LSC-014`, `LSC-015`, `LSC-016`, `LSC-020`, `LSC-021`, `LSC-022`, `LSC-023` | test | `tests/lit.rs` with a software driver, J1 |
| `LSC-030`, `LSC-032`, `LSC-033`, `LSC-034`, `LSC-035`, `LSC-040` | test | `tests/lit.rs` |
| `LSC-031`, `LSC-051`, `LSC-052` | test | Unit tests of `draw/light.rs`, `draw/gpu/surfaces.rs` and `draw/wgsl.rs`, J2 |
| `LSC-041`, `LSC-050` | test | `tests/figures.rs` |

The time behaviour of the section Quality has no test. Its proof is the measuring on the Mac with
`scripts/scene-gallery.sh speed`, which is still to come.
