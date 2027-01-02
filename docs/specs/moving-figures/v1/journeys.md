# moving-figures: acceptance journeys (feature, v1)

## J1 A figure from a file

1. Read a file with `load_model`, play its motion with a `Player`, and give `Model::objects` to the scene in every frame (`MVF-030`, `MVF-012`).
2. Press the figure: it is chosen where it shows (`MVF-020`).

## J2 The courtyard

1. Open the page Courtyard of `scene-gallery`: 24 figures walk, and the camera follows one of them (`MVF-004`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `MVF-001`, `MVF-003`, `MVF-013`, `MVF-020`, `MVF-021` | test | `tests/figures.rs` |
| `MVF-002`, `MVF-004` | test | `tests/lit.rs` with a software driver, J2 |
| `MVF-010`, `MVF-011`, `MVF-012` | test | Unit tests of `solid/motion.rs` |
| `MVF-030`, `MVF-031`, `MVF-032`, `MVF-033` | test | `tests/model.rs`, J1 |

The time behaviour of the section Quality has no test. Its proof is the measuring on the Mac with
`scripts/scene-gallery.sh speed`, which is still to come.
