# edit-beside: acceptance journeys (feature, v2)

## EJ1 Write a rule

1. The user types the start of a name; the list shows what fits, and Tab completes it (`EDB-001`, `EDB-010`, `EDB-012`, `EDB-013`).
2. The drawing shows the new rule. A wrong sign is marked and named, and the drawing stays (`EDB-002`).
3. The user goes back step by step, and to the first text with one press (`EDB-003`).

## EJ2 Learn the notation

1. The user opens the list without a letter and closes it with Escape (`EDB-011`, `EDB-012`).
2. The user opens the help and puts an example into the text (`EDB-015`, `EDB-051`).

## EJ3 Move a state

1. The user drags a state; the text shows its new place, and the others stay (`EDB-030`, `EDB-033`, `EDB-034`).
2. The user moves it by one step with Alt and an arrow key (`EDB-031`).

## EJ4 Change the values of a chart

1. The user types a number, adds a row and takes both back (`EDB-040`, `EDB-041`, `EDB-043`).

## EJ5 Find a mistake by its line

1. The user breaks a text of several lines, some longer than the field is wide. The message says a line; the same number stands red
   before the marked place (`EDB-070`, `EDB-072`).
2. The user makes the window narrower, scrolls and adds lines at the end; each line keeps its own number (`EDB-071`).
3. The user selects all and copies; the clipboard has the text without numbers (`EDB-073`).
4. The user opens the Markdown editor; its source has numbers too (`EDB-074`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `EDB-001` to `EDB-003`, `EDB-010`, `EDB-013` | test | EJ1 |
| `EDB-004` | test | An editor without a handler |
| `EDB-011`, `EDB-012`, `EDB-015`, `EDB-017`, `EDB-051` | test | EJ2, a new name that is the start of a known one |
| `EDB-014`, `EDB-050`, `EDB-053` | demonstration | The pages `syntax-diagrams` and `state-machines` of the gallery, wide, dark and at 360 points |
| `EDB-016`, `EDB-020` to `EDB-023` | test | Unit tests of the notations, also with broken and long texts |
| `EDB-030`, `EDB-031`, `EDB-033`, `EDB-034` | test | EJ3 |
| `EDB-035` | test | A drag while a line cannot be read |
| `EDB-032` | test | A drag with a finger on a part that is not selected, and on the selected one |
| `EDB-040` to `EDB-043` | test | EJ4, unit tests of the table |
| `EDB-052` | test | The accessibility tree in EJ1 |
| `EDB-070` to `EDB-073` | test | EJ5, a text to read, an empty text, a line without a space |
| `EDB-074` | test | EJ5 with the source of a document |
| `EDB-060` | test | Debug output of a draft and a table |
