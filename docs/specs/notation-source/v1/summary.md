# Write notations beside their drawing

## In short

Chess games, chemical formulas, songs, family trees and many other drawings are made from a text. That text now stands beside each
drawing in the gallery, and each change shows at once. The editor offers what can come next, explains the notation with examples and
says mistakes in words, in English and in German.

## What changes

| Topic | Before | After |
|---|---|---|
| Timing, chess, chemistry, chords, formulas and algorithms | Some pages had one plain field, most examples were only to look at | Every example can be changed, with help |
| Family trees, proteins and reaction schemes | Could only be built by a program | Have a text of their own |
| Mermaid, JSON, Markdown and bibliography | Only to look at | Text beside the drawing, with help |
| Mistakes | A short sentence | Line, column and cause, and the place is marked |

## What it looks like

![A family written in lines](design/family.png)

![A chess game and its text](design/chess.png)

![Chemical formulas, each with a button to edit it](design/formulas.png)

## What you decide

| Point | What it means |
|---|---|
| Text beside every example | Decided on 2026-12-31. |
| Known notations stay | A text from another program can be pasted. Additions of the library are names that other programs ignore. |

## Terms and idea explained

- **Notation:** the way in which something is written as text, such as `H2SO4` for sulfuric acid.
- **PGN:** the text in which chess programs write games.

Example: Mia puts the caret behind the third move of a game. The editor offers the moves that the rules allow there. She picks one, and
the board shows it.

## Status

| Step | State | Deviation |
|---|---|---|
| Suggestions, help and mistakes for all notations, English and German | done | None |
| The 15 pages of the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Nobody has to know a notation by heart. | `NTS-001`, `NTS-002` |
| Every change can be taken back. | `NTS-010`, `NTS-012` |
| No text stops the program. | `NTS-004` |

## The contract in prose

Each notation has three functions. One takes a text and a caret and gives what can stand there. One gives the examples of the help. One
turns the error of the reader into a place and words. The application passes them to the editor and draws the text whenever it changes.
If a text has a mistake, the last drawing stays, except where the drawing can show the text all the same, such as a document.

Four kinds of drawings got a text that had none: families, proteins with their crossings, reaction schemes, and chess positions with
marks. A family that was written is read as the same family again.
