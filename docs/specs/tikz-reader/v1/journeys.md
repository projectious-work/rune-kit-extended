# tikz-reader: acceptance journeys (feature, v1)

## TJ1 Paste a picture from a paper

1. The user pastes a whole document into the field; its first picture is drawn (`TKZ-001`, `TKZ-040`).
2. One option is not known. It is named below the field, and the rest stands in the drawing (`TKZ-003`, `TKZ-041`).
3. The user deletes a bracket. The place is named and the last drawing stays (`TKZ-004`).
4. One press brings the first code back (`TKZ-040`).

## TJ2 Look at it on a phone

1. The drawing fills the width of the window; the user chooses another one (`TKZ-042`).
2. A button opens the code, which has the window to itself (`TKZ-042`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `TKZ-001` to `TKZ-004` | test | Unit tests in `src/model/drawing/tikz/tests.rs`, with places and loops from the rules of the manual |
| `TKZ-005`, `TKZ-006` | test | Changed texts and greedy texts there, `tests/hostile_input.rs` |
| `TKZ-007` | test | `tests/hostile_input.rs` |
| `TKZ-010` to `TKZ-013` | test | Unit tests, `tests/tikz_reader.rs`; pictures in the light and in the dark |
| `TKZ-020` to `TKZ-022` | test | Unit tests: the help can be read, options for a caret, the German form of each text |
| `TKZ-040` to `TKZ-042` | test | `tests/tikz_reader.rs`: TJ1 and TJ2; `tests/mobile_gallery.rs` |
