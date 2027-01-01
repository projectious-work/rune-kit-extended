# diagram-texts: acceptance journeys (feature, v1)

## DJ1 Grow a mind map

1. The user adds a line to the outline; the map shows the new concept (`DGT-030`, `DGT-080`).
2. The user takes it back, and returns to the first text with one press (`DGT-080`).

## DJ2 Write a proof with the list

1. The user types `from` and the start of a name; the list offers the statement (`DGT-010`).
2. Until the name is complete, its place is marked and the last proof stays (`DGT-001`, `DGT-060`).

## DJ3 Change a net and play it

1. The user fires a transition; the text stays (`DGT-082`).
2. The user adds a place; the net shows it below the others and begins anew (`DGT-021`, `DGT-082`).

## DJ4 Use the buttons of a page

1. The user presses "Show downwards"; the text says the new direction, and undo takes it back (`DGT-081`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `DGT-001`, `DGT-003` to `DGT-006` | test | Unit tests of each notation, with mistakes, comments, quotes, formulas and limits |
| `DGT-002` | test | Each kind is written and read again, with names full of signs |
| `DGT-010`, `DGT-011`, `DGT-013` | test | Unit tests of the options for each place, each option and each line of the help is read |
| `DGT-012` | test | `ger001` and `ger002`, and each option, help and mistake has a German text |
| `DGT-020`, `DGT-021`, `DGT-030`, `DGT-031`, `DGT-040`, `DGT-041`, `DGT-050`, `DGT-060`, `DGT-070` | test | Unit tests of the kind |
| `DGT-080`, `DGT-081`, `DGT-082` | test | DJ1 to DJ4 in `tests/diagram_texts.rs` and `tests/drawing_pages.rs` |
| `DGT-083` | demonstration | The four pages at 360 points, light and dark |
