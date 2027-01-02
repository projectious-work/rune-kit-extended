# text-copying: acceptance journeys (feature, v3)

## RJ1 Take a formula along

1. The user clicks a formula three times; all of it is marked (`TXC-001`, `TXC-006`).
2. They copy it and put it into another program, which shows its source (`TXC-001`).
3. They select a sentence with two formulas; the copy has both as they are written (`TXC-002`).

## RJ2 Take an algorithm along

1. The user clicks a line and selects all (`TXC-003`).
2. The copy has every line with its depth, and a long name as a whole (`TXC-003`, `TXC-005`).

## RJ3 Quote a comment

1. The user selects the words of a comment and copies them (`TXC-004`).

## RJ4 Read the gallery

1. The user selects the description of a page, then the name of an example (`TXC-010`).
2. They select the name of a state in a diagram and a label at an axis (`TXC-012`).

## RJ5 Check an address before approving

1. An agent proposes a mail. The user selects the address in the approval and copies it into their address book (`TXC-008`, `TXC-011`).
2. They select the label and the value together (`TXC-009`).

## RJ6 Take numbers along

1. The user drags over some cells of a table and pastes them into a spreadsheet; each value has its cell (`TXC-014`).
2. A press on one of the rows still selects the row (`TXC-013`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `TXC-001`, `TXC-002`, `TXC-006` | test | `tests/math_typesetting.rs`; for documents `tests/document_formulas.rs` |
| `TXC-003`, `TXC-005` | test | `tests/algorithms.rs` |
| `TXC-007` | test | `tests/drawings.rs` |
| `TXC-004` | test | `tests/comments.rs` |
| `TXC-008`, `TXC-010`, `TXC-012`, `TXC-014` to `TXC-016`, `TXC-018` | test | `tests/gallery_copying.rs`; for songs also `tests/chords.rs` |
| `TXC-013` | test | `tests/gallery_copying.rs`, and the tests of each view that press, drag and use the keys |
| `TXC-017` | inspection | `src/view/tokens/legible.rs` |
| `TXC-009`, `TXC-011` | test | `tests/action_approval.rs`; for the version history `tests/version_history.rs` |
| `TXC-001`, `TXC-002` | demonstration | The web gallery in Chromium, with the mouse and with a finger |
