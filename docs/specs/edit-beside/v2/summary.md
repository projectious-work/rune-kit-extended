# Change a drawing by its text, its values or by dragging

## In short

Beside a drawing stands the text that it is made from, and beside a chart the table with its values. Each change shows at once. The
text helps while one writes: it offers what can stand at the caret and explains the notation with examples. Parts of a drawing can be
dragged where that makes sense.

## What changes

| Topic | Before | After |
|---|---|---|
| Syntax diagrams | A plain text field | Suggestions, help, marked mistakes, undo |
| State machines | Only to look at and run | Written as text, and states can be dragged |
| Charts | Only to look at | A table beside the chart changes it |
| Lines of a text | Without numbers | Each has its number, also in the Markdown editor |
| Other applications | Had to build this themselves | Three components for any notation, drawing or table |

## What it looks like

![Rules of a grammar while they are written](design/suggestions.png)

![A state is dragged](design/drag.png)

![A mistake in line 10](design/numbers.png)

## What you decide

| Point | What it means |
|---|---|
| Text and tables everywhere, dragging in drawings | Decided on 2026-12-31. A palette for new parts is not included. |
| The text leads | A drag changes one place in the text, so undo is the same for both. |
| The last good drawing stays | While someone types, a mistake does not make the drawing vanish. |

## Terms and idea explained

- **Notation:** the way in which a drawing is written as text, such as `q0 -> q1: a` for a transition.
- **Caret:** the place in the text where the next letter appears.

Example: Mia types `uns` in a rule. A list offers "unsigned number" and "unsigned integer". She presses Tab, and the new box appears in
the diagram.

## Status

| Step | State | Deviation |
|---|---|---|
| Components and their tests | done | None |
| Three pages in the gallery | done | None |
| All other pages | done | None |
| Numbers of the lines | not started | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Nobody has to know the notation by heart. | `EDB-010`, `EDB-014`, `EDB-015` |
| Every change can be taken back. | `EDB-003`, `EDB-040` |
| What was not moved stays where it is. | `EDB-033` |
| Everything works with the keyboard. | `EDB-012`, `EDB-031`, `EDB-050` |
| A mistake is found by its line. | `EDB-070`, `EDB-072` |
| Texts and values appear in no debug output. | `EDB-060` |

## The contract in prose

The application owns the text. With each change the editor tells it, and the application reads the text, draws it or reports a mistake.
The library reads two notations itself: the rules of a grammar, and the states and transitions of an automaton. For any other one the
application gives the options for a text and a caret, and the lines of the help.

A kind of drawing says which parts can be moved and in which steps. The view shows an outline while the user drags, and reports the
distance at the end. The application changes the text, and the drawing follows. All other parts stay where they are.

The table beside a chart holds numbers and texts. The user types, pastes, adds and removes rows, and each of these can be taken back.
