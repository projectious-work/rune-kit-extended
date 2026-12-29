# scientific-charts: acceptance journeys (feature, v1)

## J1 Compare trials

1. Show trials with four properties in three groups: point clouds, histograms and correlations (`SCC-002`).
2. Press V: the same trials as lines. Drag along an axis: the others become quiet, and the note counts those inside (`SCC-005`).
3. Press Backspace on that axis: all are back (`SCC-005`).

## J2 Read a field

1. Show the heat of a plate: lines carry their levels. Arrow keys read the value at each crossing (`SCC-010`, `SCC-011`).

## J3 Read a sound

1. Show the spectrogram of a rising tone: the line rises; the readout gives seconds, hertz and decibels (`SCC-020`).

## J4 Refused data

1. One variable, places that fall and a window of 100 samples are errors (`SCC-001`, `SCC-020`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `SCC-001` to `SCC-006` | test | J1, J4, model tests |
| `SCC-010` to `SCC-012` | test | J2, model tests |
| `SCC-020`, `SCC-021` | test | J3, J4, model tests |
| `SCC-030`, `SCC-031` | test | Model tests |
| `SCC-050` to `SCC-056` | test | `tests/special_charts.rs` |
| `SCC-053`, `SCC-056` | demonstration | The page `scientific` of the gallery |
| `SCC-060`, `SCC-061`, `SCC-070` | test | Tests with odd data and the limits |
