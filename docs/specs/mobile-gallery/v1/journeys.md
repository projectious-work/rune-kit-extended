# mobile-gallery: acceptance journeys (feature, v1)

## J1 Look around on a phone (headless, 390 by 844 points and 360 by 780 points, touch)

1. Open the gallery: the frame shows, not the title bar of the desk; at 1,200 by 800 points it is the other way round (`MOG-001`).
2. Open the list and tap *Forms*: the page opens. Go back with the bar, then from another page with the system's way back (`MOG-002`, `MOG-003`).
3. Hold the phone sideways: the navigation stands at the side (`MOG-001`).
4. Open every page: none fails, and nothing stands outside or is too small (`MOG-010`, `MOG-011`, `MOG-012`, `MOG-013`).
5. Change appearance in the settings (`MOG-003`).

## J2 Build the apps

1. Check `examples/mobile` for both triples (`MOG-020`, `MOG-021`).
2. Run both scripts on a machine without the tools: each names what is missing and changes nothing (`MOG-022`).

## J3 Try it on a device

1. Build and start the app with one command. Go through the lines of `trial`. Share the recording (`MOG-030`, `MOG-031`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `MOG-001` to `MOG-003`, `MOG-010` to `MOG-013` | test, inspection | J1, `tests/mobile_gallery.rs` |
| `MOG-020`, `MOG-023` | test | `tests/mobile_gallery.rs` compares manifests and lock files |
| `MOG-021`, `MOG-022` | test | J2 |
| `MOG-030`, `MOG-031` | demonstration | J3, with the owner of the devices; the quality requirements are tried there too |
