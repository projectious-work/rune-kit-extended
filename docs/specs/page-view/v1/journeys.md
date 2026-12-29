# page-view: acceptance journeys (feature, v1)

## PJ1 Read

1. The user scrolls, goes to page 4 by its number and to a part by its name (`PGV-001`, `PGV-002`).

## PJ2 Keyboard only

1. The user reads, searches and changes the size without a pointer (`PGV-040`).

## PJ3 Size

1. The user makes the page larger; the line at the top stays (`PGV-003`, `PGV-022`).

## PJ4 Search

1. The user searches and goes from match to match, over pages (`PGV-011`).

## PJ5 Text

1. The user reads the text instead of the page (`PGV-012`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `PGV-001` to `PGV-003` | test | Unit tests of the places, PJ1, PJ3 |
| `PGV-010`, `PGV-011` | test | Unit tests with sizes, parts and matches of a stranger, PJ4 |
| `PGV-012` | test | PJ5 and the accessibility tree |
| `PGV-020` to `PGV-022` | test | Tests with failed, late and too large answers and with another document |
| `PGV-030` | test | A document of many pages |
| `PGV-031`, `PGV-032` | test | Measured distances and sizes for touch; pictures light, dark and 360 points wide |
| `PGV-040` | test | PJ2 |
