# drawings: acceptance journeys (feature, v1)

## DJ1 Read a word

1. The user reads a symbol with a button of the application and sees the new state filled (`DRW-034`).
2. After the last symbol the page says whether the word is accepted.

## DJ2 Keyboard only

1. The user walks through the parts of a net with the arrow keys and hears each one (`DRW-022`, `DRW-023`).
2. Enter on a transition lets the application fire it (`DRW-041`).

## DJ3 On a phone

1. A small automaton shows as a whole (`DRW-021`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `DRW-010`, `DRW-011` | test | `src/model/drawing/tests.rs`; the check `model-without-rune` of `cargo xtask fitness` |
| `DRW-012` | test | `sketched` in `tests/drawing_kinds.rs`; `tests/german_texts.rs` |
| `DRW-020` | test | Contrast tests in `tests/tokens_and_stories.rs`; pictures of `tests/drawing_pages.rs` |
| `DRW-021` to `DRW-024` | test | `tests/drawing_pages.rs` |
| `DRW-025` | test | `tests/gallery_export.rs` |
| `DRW-030` to `DRW-034` | test | `tests/drawing_kinds.rs`, `src/model/drawing/links/tests.rs` |
| `DRW-040` to `DRW-042` | test | `tests/drawing_kinds.rs` |
