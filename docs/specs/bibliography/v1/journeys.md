# bibliography: acceptance journeys (feature, v1)

## BJ1 Follow a citation

1. The user presses the first citation. Its work is in view and marked (`BIB-050`).
2. The user presses "Back to the text". The citation is in view and marked (`BIB-050`).

## BJ2 Keyboard only

1. The user goes to a citation with Tab, activates it with Enter, and comes back with Enter (`BIB-051`).

## BJ3 Another style

1. The user chooses names and years. Labels and order of the list change, the marked work stays (`BIB-010`, `BIB-011`,
   `BIB-055`).

## BJ4 A file with mistakes

1. The user reads a file with two mistakes. Their lines show, one work is missing and named, the others are there (`BIB-004`,
   `BIB-014`, `BIB-053`).

## BJ5 Take the works along

1. The user copies the list and the BibTeX of the cited works (`BIB-054`).

## BJ6 A long list

1. The text cites 450 works. 200 show; more come at a press, or when a citation leads to one of them (`BIB-056`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `BIB-001` to `BIB-005` | test | Unit tests of the reader |
| `BIB-010` to `BIB-015` | test | Unit tests of the labels, BJ3, BJ4 |
| `BIB-020` to `BIB-022` | test | Unit tests of the list, also in German |
| `BIB-023` | test | Unit test with signs of Markdown in a title; test of the signs that show |
| `BIB-030` | test | Unit test that reads what was written |
| `BIB-040`, `BIB-041` | test | Unit tests with deep, long and broken files and texts |
| `BIB-050` to `BIB-056` | test | BJ1, BJ2, BJ4 to BJ6, a test of the event for links |
| `BIB-057` | test | Measured distances and sizes for touch; pictures light, dark and 360 points wide |
