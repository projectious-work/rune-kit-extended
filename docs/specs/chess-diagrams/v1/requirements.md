# chess-diagrams: requirements (feature, v1)

Normative, *EARS* style. IDs `CHD-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Positions

- **CHD-001** The reader SHALL accept a position as the *PGN* standard describes *FEN*, and SHALL write it in the same form. The board alone
  SHALL be enough. A diagram MAY show any pieces, also without kings.
- **CHD-002** IF a text is no position, THEN the reader SHALL refuse it with the place and kind of the fault, and nothing of the text. A
  right to castle without king and rook in their places SHALL be left out.

## Rules

- **CHD-010** The model SHALL give all moves that the rules of the *FIDE* allow, and no other: castling, taking in passing and what a
  pawn becomes included. It SHALL say when a position is mate or stalemate.
- **CHD-011** Moves SHALL be written in short notation with the least that tells them apart, and with the signs for check and mate. The
  reader SHALL also accept them with more than needed.

## Games

- **CHD-020** The reader SHALL accept games in *PGN* with tags, comments of both kinds, signs, side lines, results, and the commands
  `%csl` and `%cal` for colored squares and arrows. Other commands SHALL be kept.
- **CHD-021** WHEN a game is written, reading it again SHALL give the same moves, side lines, comments, signs and marks. No line SHALL
  be longer than 80 signs, unless one word is. A side line that begins with the move that it stands beside SHALL stay a side line.
- **CHD-022** The reader SHALL accept several games in one text. A comment behind a result SHALL belong to the game that ended
  there, one above the first fact to the game that follows.
- **CHD-023** IF a text exceeds one of the limits, is broken, or holds a move that the rules do not allow, THEN the reader SHALL refuse
  it with the line, the column and the kind of the first fault, and nothing of the text. It SHALL NOT call itself for each side line.

## Playing

- **CHD-030** WHEN a move is played at a place that has moves already, the model SHALL go to the same move or add a side line. A side line
  SHALL become the game, and a move SHALL go with all that follows it, when the user asks for it. The last such change SHALL be taken
  back on demand.
- **CHD-031** WHERE the host lets the user play a side, the user SHALL move its pieces by dragging, by pressing the piece and then its
  square, and by keyboard. The board SHALL show where a chosen piece can go. A move that the rules do not allow SHALL change nothing,
  and that SHALL be announced.
- **CHD-032** The board SHALL turn, so that either side is at the bottom.
- **CHD-033** The board and the moves SHALL each be one stop of the Tab key. On the board the arrow keys SHALL move, Enter and Space SHALL
  take and put down, and Escape SHALL let go. In the moves Left and Right SHALL go through the game, Up and Down to the side lines, and
  Home and End to its ends.
- **CHD-034** WHEN a pawn arrives on the last row, the view SHALL ask what it becomes, by pointer and by keyboard.

## Moves as text

- **CHD-040** The moves SHALL stand as running text with their numbers. Side lines SHALL stand below the move that they replace, indented
  up to four levels. The shown move SHALL have a ground of its own and a line below it.
- **CHD-041** The view SHALL build only the lines in view.
- **CHD-042** A comment of any length SHALL NOT stop the view; what is too long SHALL show in part.
- **CHD-043** A number SHALL stay on one line with its move, and castling and results SHALL NOT break.

## Drawing

- **CHD-050** The pieces SHALL be drawings of this project, each inside its square. No drawing of another set SHALL be copied.
- **CHD-051** A diagram SHALL be a figure whose description names every piece with its square. The board SHALL be a grid whose cells say
  square and piece, and the shown move SHALL be announced.
- **CHD-052** A diagram SHALL show the whole board or a part, from either side, in color or with lines as on paper, with or without the
  names of files and ranks, with colored squares, arrows, a caption and the number of pieces.
- **CHD-053** The board SHALL be exported as a picture, and the moves of the game as rows, as `chart-export` describes.

## Look and use

- **CHD-060** Distances, colors and type SHALL come from the design layer and `ChessTokens`, texts from `ChessMessages`. Separate controls
  SHALL stand apart by `space.related`. WHERE the `Kit` has touch sizes, every button SHALL be at least 44 points high and wide, and the
  lines of the moves at least 32 points high.
- **CHD-061** From 640 points on the moves SHALL stand beside the board, below that under it. Everything SHALL fit into 360 points.
- **CHD-062** Black pieces SHALL have a contrast of at least 4.5 to 1 to every square, and marks at least 3 to 1 to
  light squares, in every theme. Check, choice and targets SHALL be
  told by form, not by color alone.

## Quality

- **Functional suitability (correctness):** six positions with published counts agree (`CHD-010`).
- **Performance efficiency (capacity):** a game of 4,000 moves builds fewer than 2,000 elements at a time (`CHD-041`).
- **Interaction capability (accessibility):** 0 actions need a pointer (`CHD-033`, `CHD-034`).

## Security and data

The texts are untrusted input. *Denial of service:* `CHD-023`, `CHD-041` and `CHD-042` bound the work. *Information disclosure:* faults
hold nothing of the text (`CHD-002`, `CHD-023`). Nothing in a text is run, opened or fetched.

**Data and class:** what the game holds, such as names of players; class set by the host. It is held in memory only. **Secrets,
authentication, cryptography:** none.
