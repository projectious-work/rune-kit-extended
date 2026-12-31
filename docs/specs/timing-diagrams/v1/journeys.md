# timing-diagrams: acceptance journeys (feature, v1)

## TJ1 Read a data sheet

1. The user sees the signals of a memory over one time axis and finds the time from the address to the data (`TMD-021`, `TMD-030`).
2. They select the measure and hear between which edges it lies (`TMD-020`).

## TJ2 Bring a drawing along

1. The application gives a text of WaveDrom and shows it unchanged (`TMD-040`).
2. A fault in the text is told with its line and column (`TMD-041`).

## TJ3 Turn a bit

1. The user opens a field of a register with Enter, and the application turns its bit (`TMD-055`, `TMD-060`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `TMD-010`, `TMD-011` | test | `tmd_010_wrong_signals_are_refused`, `tmd_050_wrong_fields_are_refused` in `tests/drawing_timing.rs` |
| `TMD-012`, `TMD-020` to `TMD-023` | test | `tests/drawing_timing.rs` |
| `TMD-024`, `TMD-032` | test | Pictures of `tests/drawing_pages.rs` in light, dark and on a phone; `tmd_032_an_arrow_keeps_clear_of_values` |
| `TMD-030`, `TMD-031` | test | `tmd_030_measures_have_strips_of_their_own` |
| `TMD-040` to `TMD-042` | test | `tests/drawing_timing.rs` |
| `TMD-050` to `TMD-055` | test | `tests/drawing_timing.rs` |
| `TMD-060` | test | `tests/drawing_pages.rs` |
