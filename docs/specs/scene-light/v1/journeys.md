# scene-light: acceptance journeys (feature, v1)

## J1 Walk through the cave

1. Open the page Cave, press a place: the figure walks there, and the light and the shadows of the rock follow
   (`SLT-001`, `SLT-002`, `SLT-010`, `SLT-030`).
2. Two torches light one place: it gets brighter and stays orange (`SLT-016`).
3. Collect a crystal with the keys, then with a gamepad (`SLT-031`).

## J2 Look at the map

1. Zoom in: pixels stay hard and no seam shows (`SLT-012`).
2. Take the light away: the scene looks as by day (`SLT-017`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `SLT-001`, `SLT-002`, `SLT-003` | test | Unit tests of the module `draw::flat::shadow`; `SLT-002` compares random places with the line of sight |
| `SLT-010`, `SLT-011`, `SLT-012`, `SLT-013`, `SLT-014`, `SLT-015`, `SLT-016`, `SLT-017` | test | `crates/scene/tests/lights.rs`, with and without a graphics card |
| `SLT-030`, `SLT-031` | test | `crates/scene/tests/gallery.rs` with pictures of the page Cave |
| `SLT-031` | demonstration | The page Cave of `scene-gallery` with a gamepad and with sound |
| `SLT-002` | test | Times: `slt002_the_promised_time` in `crates/scene/tests/lights.rs`, results in `docs/performance.md` |
