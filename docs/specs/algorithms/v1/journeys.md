# algorithms: acceptance journeys (feature, v1)

## J1 Read a text

1. Read an algorithm in the notation of `algpseudocode`, and one with the capital letters of `algorithmic`: kinds, depths and texts are
   right (`ALG-001`, `ALG-002`, `ALG-010`).
2. Read formulas, names, code and `\Return` within a line, also with hidden signs (`ALG-011`).
3. Leave a block open, close one that is not open, forget a brace, use an unknown command: each mistake comes with its line
   (`ALG-002`, `ALG-012`).
4. Exceed each limit by one (`ALG-013`).

## J2 Look at an algorithm

1. Draw a search with inputs, remarks and blocks within blocks: light, dark with German keywords, and 360 points wide (`ALG-020`,
   `ALG-041`).
2. Leave out the lines that close a block: the numbers have no gaps (`ALG-003`, `ALG-023`).
3. Write a formula that cannot be read: it stays as it is written (`ALG-021`).
4. Draw five hostile texts at the limit (`ALG-013`).

## J3 Walk through and take along

1. On the page `algorithms` of the gallery, go through Euclid's algorithm step by step: the marked line moves, and its name says so
   (`ALG-023`, `ALG-040`).
2. Write an own algorithm there, then make a mistake: the message names the line, and the last algorithm stays (`ALG-012`).
3. Export the search as a table and as a picture (`ALG-022`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `ALG-001` to `ALG-003` | test | J1 and J2, `src/model/algorithm/tests.rs` |
| `ALG-010` to `ALG-012`, `ALG-030` | test | J1, `src/model/algorithm/tests.rs` |
| `ALG-013` | test | J1 and J2, `src/model/algorithm/tests.rs` and `tests/algorithms.rs` |
| `ALG-020` to `ALG-022` | test | J2 and J3, `tests/algorithms.rs`, `tests/gallery_export.rs` |
| `ALG-023`, `ALG-040`, `ALG-041` | test | J2 and J3, `tests/algorithms.rs`, `tests/gallery_algorithms.rs` |
| `ALG-020`, `ALG-023` | demonstration | The page `algorithms` of the gallery |
