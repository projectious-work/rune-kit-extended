# formula-input: acceptance journeys (feature, v1)

## FJ1 Write a formula

1. The user types; the preview follows, and each change is reported (`FOI-001`, `FOI-002`).
2. The user selects a letter, presses the fraction and types the denominator (`FOI-020`, `FOI-041`).
3. The user fills a matrix with Tab and leaves the field with the same key (`FOI-023`).

## FJ2 Make a mistake

1. An unknown command is marked and named; the last formula and all places stay (`FOI-010`, `FOI-011`).

## FJ3 Any window, any input

1. The user inserts a root with keys alone (`FOI-040`, `FOI-041`).
2. At 360 points with a finger every button is reached (`FOI-040`).

## FJ4 In a document

1. The user writes a formula in a sentence, opens it again and gives it a line of its own (`FOI-050`, `FOI-051`).
2. The button is off in code, and Escape changes nothing (`FOI-052`).
3. In the block editor a formula of its own is a block, and a cell takes one too (`FOI-054`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `FOI-001`, `FOI-002` | test | FJ1 |
| `FOI-003`, `FOI-021` | test | Unit tests of the text functions, also with broken texts |
| `FOI-010`, `FOI-011` | test | FJ2 |
| `FOI-020` to `FOI-023` | test | FJ1, each group of signs |
| `FOI-030`, `FOI-031`, `FOI-060` | test | Limits, field without a handler, debug output |
| `FOI-040`, `FOI-041` | test | FJ3 |
| `FOI-042` | demonstration | The page `formula-input` of the gallery |
| `FOI-050` to `FOI-053` | test | FJ4, unit tests of the change in Markdown |
| `FOI-054` | test | FJ4 in the block editor: a sentence, a block and a cell |
