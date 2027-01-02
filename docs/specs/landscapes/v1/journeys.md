# landscapes: acceptance journeys (feature, v1)

## J1 Look at the landscape

1. Open the page Forest of `scene-gallery`: it says that the landscape grows, then the tour starts (`LND-030`).
2. Watch the tour through its seven places at all four times of the day (`LND-010`, `LND-012`, `LND-013`, `LND-015`).
3. Choose Walk and go along the path with W, A, S and D; then choose Fly (`LND-030`).

## J2 Measure

1. Choose a detail and a number of trees, then Measure; wait a little more than two minutes (`LND-031`, `LND-034`).
2. Choose "Copy the result" and paste it somewhere (`LND-032`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `LND-001`, `LND-002`, `LND-003`, `LND-004`, `LND-020` | test | Unit tests of `src/land/tests.rs` |
| `LND-010`, `LND-014` | test | `tests/land.rs` with a software driver, J1 |
| `LND-011` | test, inspection | `tests/land.rs`. The 107 pictures of the other tests from before and after this change were compared once; only the new button in the row of pages differed |
| `LND-012`, `LND-013`, `LND-015` | inspection | Pictures of all places in `design/`, J1 |
| `LND-040` | inspection | `Plant` in `src/land/woods.rs` |
| `LND-041`, `LND-042` | test | `src/draw/land/tests.rs` |
| `LND-021` | test | Unit test of `draw/wgsl.rs` |
| `LND-022` | inspection | `src/land/`: no file is read, and the package names no new dependency |
| `LND-023` | test | Unit tests of `src/land/scan.rs` |
| `LND-035` | test, inspection | J1 with and without `target/scene-gallery/scans` |
| `LND-030`, `LND-031`, `LND-032`, `LND-033` | test | `tests/gallery.rs`, J1, J2 |
| `LND-034` | test | `tests/land.rs` with a software driver, J2 |
