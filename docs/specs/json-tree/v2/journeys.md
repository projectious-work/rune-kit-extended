# json-tree: acceptance journeys (feature, v2)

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

## JJ6 Correct a value

1. The user goes to a number, presses Enter, types another one and presses Enter; the tree shows it and has the focus (`JST-062`,
   `JST-064`, `JST-074`).
2. The user types letters instead of a number. The field stays, and a line says why. Escape leaves the old number (`JST-065`, `JST-064`).
3. The user undoes the change and redoes it (`JST-056`, `JST-073`).

## JJ7 Add and remove

1. The user adds an entry to an object, writes its name and then its value (`JST-067`).
2. The user gives it the name of another entry and reads why that is not possible (`JST-065`).
3. The user duplicates it and removes the first of the two (`JST-068`).

## JJ8 Put in order

1. The user moves a line of the order up with the keyboard, and into another list and out again (`JST-069`, `JST-070`).
2. The user drags an entry between two others and into a list; the place shows before the drop (`JST-072`).
3. The user drags a list onto one of its own entries; nothing changes (`JST-072`).

## JJ9 Change the kind

1. The user opens the menu of a row, chooses *Text* for a number, and finds the kinds that would lose entries disabled for a list
   (`JST-043`, `JST-071`).

## JJ10 Text and tree together

1. In the gallery the user changes a value in the tree; the text beside it changes at this place only, and undo in the text brings both
   back (`JST-080`, `JST-040`).
2. The user breaks the text; the tree stays, says that it is locked, and takes changes again once the text is right (`JST-081`, `JST-061`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `JST-001` to `JST-004` | test | Acceptance tests of the reader with valid, broken and too large texts |
| `JST-010`, `JST-011` | test | JJ1, JJ3 |
| `JST-012` | test | JJ4 |
| `JST-020` to `JST-022` | test | JJ2, a test with a text of one million letters |
| `JST-023` | test | Measured distances and sizes for touch at 360 points, also with the menu and a field open |
| `JST-030` | test | JJ5 |
| `JST-040` to `JST-051` | test | Acceptance tests of each change and each refusal with exact texts, each row of the table, and a chain of changes whose results are read again |
| `JST-055` to `JST-058` | test | Acceptance tests of the state, JJ6 |
| `JST-060`, `JST-061` | test | A tree without a handler, a locked tree, JJ10 |
| `JST-062` to `JST-066` | test | JJ6, JJ7, a text with line breaks, texts at and above the limits |
| `JST-067` to `JST-070` | test | JJ7, JJ8 |
| `JST-071` | test | JJ9 |
| `JST-072` | test | JJ8, with the scrolling at the edges in a long list |
| `JST-073` to `JST-075` | test | JJ6, the row of the whole document |
| `JST-080` to `JST-082` | test | JJ10 on the page of the gallery |
