# Show chess positions and games

## In short

Users see positions and games as chess books print them, go through the moves, and play on from any place. An application gives
the usual texts of chess programs and gets them back.

## What changes

| Topic | Before | After |
|---|---|---|
| Showing a position | A picture from another program | A diagram drawn from a line of text, sharp in every size |
| Reading a game | Moves as plain text without a board | Board and moves side by side, with comments and side lines |
| Playing on | Not possible | The user moves pieces; only what the rules allow is made |

## What it looks like

![A game with its moves](design/game.png)

![Four diagrams](design/diagrams.png)

## What you decide

| Point | What it means |
|---|---|
| Own figures | The pieces are drawn for this library. They look like those of printed books, but none is copied. |
| No computer opponent | The board knows the rules. It does not say which move is good. |
| Only usual chess | Games with a shuffled first row are refused with a message. |
| Limits | A text above 4 MiB, 1,000 games or 50,000 moves is refused; the application can set others. |

## Terms and idea explained

- **FEN:** one line of text that describes a position.
- **PGN:** the text format in which chess programs and databases exchange games.
- **Side line:** moves that could have been played instead, shown below the move that they replace.
- **Figurine notation:** moves written with a small picture of the piece instead of its letter, so that they read the same in every
  language.

## Promises

| Promise | Kept by |
|---|---|
| Only moves that the rules allow are made. | `CHD-010`, `CHD-031` |
| A game that goes out reads as the same game. | `CHD-021` |
| No text can bring the application down. | `CHD-023`, `CHD-042` |
| Everything works with the keyboard and a finger. | `CHD-033`, `CHD-060` |

## The contract in prose

The application gives a position or a game as text. The library reads it and checks each move by the rules, or says where the text is
wrong and why.

A diagram shows a position for reading: in color or with thin lines as on paper, whole or in part, from either side, with colored
squares and arrows.

The view of a game adds the moves. A press on a move, the arrow keys or the buttons lead to its position. Where the application
allows it, the user moves the pieces. Another move than the one played before becomes a side line, which the user can make the game
itself or remove. The position and the whole game go to the clipboard as text, and the board goes out as a picture.
