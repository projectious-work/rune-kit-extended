# Read a grammar as diagrams

## In short

Users see the rules of a language or file format as tracks with boxes, as in many manuals, and can write the rules as
text.

## What changes

| Topic | Before | After |
|---|---|---|
| Rules of a language | Only as text | As diagrams from the same text |
| Forms of the text | – | EBNF of ISO, W3C and Wirth, and BNF |
| Narrow windows | – | Long rules continue in further rows |

## What it looks like

![The rules of a number](design/page.png)

![The same page on a phone](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| The way around is always above, the way back always below | The pattern in the TikZ manual mixes them. |
| Limits | 1,000 rules and 200 letters in a box; more is refused. |

## Terms and idea explained

- **Rule:** a name and what it stands for, for example a number that consists of digits.
- **EBNF:** a common way to write such rules as text.
- **Track:** the line that one follows with a finger; each way through it is a valid text.

Example: Ben wants to know whether a number may end with a point. He follows the track after the point and sees that at least
one digit must follow.

## Status

| Step | State | Deviation |
|---|---|---|
| Rules, reader and drawing with tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that show rules | Hand over the text or the rules, and decide what a press on a box does. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Form tells letters and rules apart, not only color. | `SYD-020` |
| An error names the line and column. | `SYD-012` |
| No track goes through a box. | `SYD-022` |
| Rules fit into a narrow window. | `SYD-023` |

## The contract in prose

The application gives rules as text or puts them together itself. It gets a drawing that all functions of the drawings work on:
moving, zooming, selecting, reading aloud and exporting.

If the text has a mistake, the application gets its line and column and shows them as it likes. Names without a rule are
drawn too, and the application can ask for them.
