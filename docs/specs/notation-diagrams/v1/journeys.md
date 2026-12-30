# notation-diagrams: acceptance journeys (feature, v1)

## NJ1 Follow a diagram

1. The user opens the page "Diagrams and proofs" and sees a pullback with its right angle (`NDG-027`).
2. A button shows the way over X in blue, another one the way over Y (`NDG-025`).

## NJ2 Read a proof with the keyboard

1. The user walks through the statements of a proof with the arrow keys (`NDG-041`).
2. For each one they hear the statement in words, its rule and its premises (`NDG-011`).

## NJ3 On a phone

1. A proof of nine statements shows as a whole (`DRW-021`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `NDG-010` | test | `tests/drawing_kinds.rs` |
| `NDG-011` | test | `tests/drawing_pages.rs` |
| `NDG-020`, `NDG-025`, `NDG-026` | test | `tests/drawing_kinds.rs` |
| `NDG-021` to `NDG-024` | test | `src/model/drawing/arrows_diagram/tests.rs` |
| `NDG-027` | inspection | pictures of `tests/drawing_pages.rs` |
| `NDG-030`, `NDG-041`, `NDG-042` | test | `tests/drawing_kinds.rs` |
| `NDG-040` | test | `src/model/drawing/proof/tests.rs` |
