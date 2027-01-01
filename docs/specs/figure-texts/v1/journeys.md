# figure-texts: acceptance journeys (feature, v1)

## FJ1 Add a part to a circuit

1. The user types an identity and the start of a word, and takes the word from the list (`FTX-020`).
2. The coil is drawn. The next line has a wrong word; it is marked and named, and the drawing stays (`FTX-003`).
3. One press brings the first text back (`FTX-040`).

## FJ2 Switch an input

1. The user presses the button of an input; the text shows the new value (`FTX-041`, `FTX-036`).
2. The user changes the symbols, and takes both back step by step (`FTX-041`).
3. A latch keeps its value while its input goes away (`FTX-042`).

## FJ3 Draw a function

1. The user writes a curve as a formula and sees it on the axes (`FTX-034`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `FTX-001` to `FTX-006` | test | Unit tests of each notation: texts read, written and read again, and wrong texts with their places |
| `FTX-020` to `FTX-022` | test | FJ1, unit tests: each example of the help is read, each option can stand where it is offered |
| `FTX-023` | test | The German form of each text of the six tables |
| `FTX-030` to `FTX-036` | test | Unit tests of each notation, FJ2, FJ3 |
| `FTX-040` to `FTX-042` | test | `tests/figure_texts.rs`: all 30 drawings, FJ1 and FJ2 |
| `FTX-043` | demonstration | Pictures of the four pages, dark and at 360 points |
