# canvas: acceptance journeys (feature, v2)

## CJ1 Draw a way

1. The user draws two shapes, joins them with an arrow, writes in them and moves one; the arrow follows (`CNV-001`,
   `CNV-003`, `CNV-040`, `CNV-047`).

## CJ2 Keyboard only

1. The user takes the tool for rectangles with a letter, sets one down with Enter, writes in it, adds a connected shape and
   removes it (`CNV-061`, `CNV-062`).

## CJ3 Change one's mind

1. The user drags a corner and presses Escape; nothing has changed. They drag it again and undo that (`CNV-031`, `CNV-042`).

## CJ4 A chart on the canvas

1. The user moves a chart of the application, goes into it with a double click, reads a value and goes out with Escape
   (`CNV-051`, `CNV-054`).

## CJ5 From a template to a presentation

1. The user inserts a template from the panel, changes the color of a shape and presents its frame (`CNV-056`, `CNV-058`,
   `CNV-285`, `CNV-293`).

## CJ6 On and off with Excalidraw

1. The user copies a part of the drawing into Excalidraw and pastes a drawing from there; what the canvas does not know is
   named (`CNV-140`, `CNV-141`, `CNV-144`).

## CJ7 Look back with a team

1. On the page `whiteboard` the user turns a line of text into notes, sorts them by color, says something about one, and the
   answer of a colleague shows (`CNV-065`, `CNV-068`, `CNV-311`).
2. They estimate a task with hidden cards, which all show together (`CNV-361`, `CNV-363`, `CNV-369`).

## CJ8 Work on one board together

1. On the page `whiteboard` the user presses "Work with others". The row of people shows who is there, and pointers with
   names move (`CNV-306`). The user hides them with the list of people (`CNV-307`) and goes along with one person
   (`CNV-308`).
2. They start a vote and the timer, give their votes and see the result with the votes of each (`CNV-340` to `CNV-353`).
3. They put a Kanban board on the canvas and drag a card over it. A place opens in the column under the card; the card
   snaps in there (`CNV-370` to `CNV-380`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CNV-001`, `CNV-061`, `CNV-062` | test | CJ1, CJ2 in the gallery with pointer and keys |
| `CNV-002`, `CNV-070` | inspection | Review of the interface; the check for network and files |
| `CNV-003` to `CNV-005` | test | Unit tests of the model with drawings beyond each limit |
| `CNV-012` to `CNV-021`, `CNV-031`, `CNV-032`, `CNV-040` to `CNV-053` | test | Unit tests with the number in their names, CJ3 |
| `CNV-022` | test | Count of the elements that are built for a small part of a large drawing |
| `CNV-054`, `CNV-055` | test | CJ4, unit test of the steps |
| `CNV-060` | test | Measured distances and sizes for touch; pictures light, dark and 360 points wide |
| `CNV-063` | test | Export of the page in the gallery in every format |
| `CNV-100` to `CNV-116` | test | Unit tests with the number in their names; a sheet with all strokes, looked at light and dark |
| `CNV-117` | test | 1,000 mixed elements in a release build |
| `CNV-071`, `CNV-118` | test | A file with foreign addresses; drawings with very many shapes and very jagged lines |
| `CNV-056` to `CNV-059` | test | CJ5 in the gallery, wide and 360 points wide |
| `CNV-064` to `CNV-069`, `CNV-073` to `CNV-075` | test | CJ7, tests with the number in their names |
| `CNV-120` to `CNV-389` | test | Tests with the number in their names, pictures of the panels in light, dark and narrow |
| `CNV-140`, `CNV-141`, `CNV-143` | test | CJ6: Excalidraw 0.18.1 opens what was written |
