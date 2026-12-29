# json-tree: acceptance journeys (feature, v1)

## JJ1 Read the data

1. The user sees the order, opens `customer` and reads the name (`JST-001`, `JST-010`).

## JJ2 Keyboard only

1. The user moves, opens and closes with the arrow keys (`JST-020`, `JST-021`).

## JJ3 Search

1. The user types a word and goes from match to match; closed parts open (`JST-011`).

## JJ4 Copy

1. The user copies a value and its path (`JST-012`).

## JJ5 Long data

1. 20,000 values build only what is in view (`JST-030`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `JST-001` to `JST-004` | test | Unit tests of the reader with valid, broken and too large texts |
| `JST-010`, `JST-011` | test | Unit tests of the rows, JJ1, JJ3 |
| `JST-012` | test | JJ4 |
| `JST-020` to `JST-022` | test | JJ2, a test with a text of one million letters |
| `JST-023` | test | Measured distances and sizes for touch; pictures light, dark and 360 points wide |
| `JST-030` | test | JJ5 |
