# notation-source: acceptance journeys (feature, v1)

## NJ1 Change an example

1. The user writes another text beside a drawing; the drawing follows (`NTS-010`).
2. A part of the text is missing. The page says where and what, and the last drawing stays (`NTS-002`, `NTS-011`).
3. One press brings back the first text (`NTS-010`).

## NJ2 Write a game of chess

1. The user puts the caret behind a move. The options are the moves that are allowed there (`NTS-001`, `NTS-006`).
2. The user plays a move on the board; the text holds it, and undo takes it back (`NTS-012`).

## NJ3 Write a family

1. The user adds a person and a child; the options offer the names that the text has (`NTS-007`, `NTS-020`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `NTS-001` to `NTS-003`, `NTS-007` | test | Each suggestion at every place of a sample of each notation; each sample with a sign less and a wrong sign |
| `NTS-004` | test | Deep and long texts for each notation |
| `NTS-005` | test | An editor with a mistake in a drawn text |
| `NTS-006`, `NTS-012` | test | NJ2; the register on the page for timing |
| `NTS-010`, `NTS-011`, `NTS-013` | test | NJ1 on all 15 pages |
| `NTS-014` | demonstration | Pictures of all pages at 360 points, light and dark at 1,200 |
| `NTS-020` to `NTS-022` | test | NJ3, unit tests of the readers |
| `NTS-030` | inspection | The texts of `NotationMessages` |
