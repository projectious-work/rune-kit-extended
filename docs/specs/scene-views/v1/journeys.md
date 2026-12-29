# scene-views: acceptance journeys (feature, v1)

## J1 Look around and choose

1. Press an object in 2D and in 3D; drag beside it; zoom and show everything (`SCV-030`, `SCV-031`, `SCV-010`, `SCV-021`).
2. Move an object: the host refuses, and it stands where it was (`SCV-033`).

## J2 Keyboard only

1. Open the list, go to an object, choose it, open it with Enter and end the choice with Escape (`SCV-032`, `SCV-034`).

## J3 Touch and narrow windows

1. Choose and turn with a finger at a width of 390 points (`SCV-036`, `SCV-050`).

## J4 Without a graphics card

1. The 3D view says why it shows nothing and lists its objects; the 2D view draws (`SCV-040`, `SCV-005`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `SCV-001`, `SCV-003`, `SCV-022` | test | `tests/gpu.rs` with a software driver |
| `SCV-002`, `SCV-003`, `SCV-004`, `SCV-010`, `SCV-020`, `SCV-021` | test | Unit tests of the models, `tests/hostile.rs` |
| `SCV-005` | test | `tests/cpu.rs` |
| `SCV-030`, `SCV-031`, `SCV-032`, `SCV-033`, `SCV-034`, `SCV-035`, `SCV-036`, `SCV-040`, `SCV-041` | test | `tests/views.rs`, J1 to J4 |
| `SCV-042` | inspection | Pictures of `scene-gallery`; no number of a color or distance in the views |
| `SCV-050` | test | `tests/gallery.rs` with pictures |
