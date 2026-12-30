# mobile-shell: acceptance journeys (feature, v1)

All windows are headless. The phone has 390 by 844 points and covers 47 points above and 34 below.

## J1 Go through an application

1. Open the frame with five places: all stand at the bottom, above the covered edge, each at least 44 points high; the title stands below
   the covered edge above. Tap one: `Selected` is reported (`MOS-001`, `MOS-002`, `MOS-004`, `MOS-005`).
2. With seven places, four and *More* show. *More* opens a sheet with the other three; tapping one reports it and closes the sheet (`MOS-002`).
3. Hold the phone sideways: the places stand at the left side, clear of the notch (`MOS-001`, `MOS-003`).
4. Press the way back: `Back` is reported (`MOS-006`).

## J2 Write and load again

1. Open the keyboard: the navigation goes, the content ends above the keyboard; close it: all is back (`MOS-010`).
2. Content that fills gets the whole room (`MOS-011`).
3. Pull the content down and let go: `Refresh` is reported once. Pull a little: nothing. While loading, pull again: nothing (`MOS-020`, `MOS-021`).
4. Do all of it by keyboard (`MOS-021`, `MOS-030`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `MOS-001` to `MOS-006` | test | J1, `tests/mobile_shell.rs` |
| `MOS-010`, `MOS-011`, `MOS-020`, `MOS-021`, `MOS-030` | test | J2, `tests/mobile_shell.rs` and `src/view/mobile/pull.rs` |
| `MOS-001` to `MOS-006`, `MOS-010`, `MOS-011`, `MOS-020`, `MOS-021`, `MOS-030` | demonstration | the trial on real devices of `mobile-gallery` |
