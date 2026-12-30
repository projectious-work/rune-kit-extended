# chess-diagrams: acceptance journeys (feature, v1)

## CJ1 Go through a game

1. The user opens a game, goes on with the buttons and the arrow keys and into a side line (`CHD-020`, `CHD-033`, `CHD-040`).
2. The user presses a move and sees its position (`CHD-040`).

## CJ2 Play with the pointer

1. The user presses a pawn, sees where it can go, and presses that square (`CHD-031`).
2. The user drags a knight. A move that the rules do not allow changes nothing (`CHD-031`).

## CJ3 Play with the keyboard

1. The user takes a pawn to the last row and chooses a rook (`CHD-033`, `CHD-034`).

## CJ4 Side lines

1. The user goes back, plays another move, makes it the game, removes it and takes that back (`CHD-030`).
2. The user copies the game as text (`CHD-021`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CHD-001`, `CHD-002`, `CHD-011` | test | Unit tests with valid and broken texts |
| `CHD-010` | test | Counts of six positions against the published ones; ends of games |
| `CHD-020` to `CHD-023` | test | Unit tests of the reader and the writer, with too large and broken texts |
| `CHD-030`, `CHD-040` | test | Unit tests of the game, CJ1, CJ4 |
| `CHD-031` to `CHD-034` | test | CJ1, CJ2, CJ3; a test that turns the board |
| `CHD-041`, `CHD-042` | test | A game of 4,000 moves; a comment that would stop the layout of text |
| `CHD-043`, `CHD-052`, `CHD-061` | test, inspection | Pictures light, dark and 360 points wide |
| `CHD-050` | test, inspection | A test that every point lies in its square; the drawings are made in this repository |
| `CHD-051` | test | The description of a diagram, the names in CJ1 |
| `CHD-053` | test | The gallery exports both games in four formats |
| `CHD-060` | test | Measured distances and sizes for touch |
| `CHD-062` | test | A test over the neutral look, the projectious theme and all color themes; pictures |
