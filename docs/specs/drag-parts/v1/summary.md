# Drag the parts of drawings

## In short

Whoever wants a part of a drawing in another place takes it with the mouse or a finger. The text beside the drawing says the new
place at once. Until now this worked only for state machines.

## What changes

| Topic | Before | After |
|---|---|---|
| Petri nets, commutative diagrams, Feynman diagrams | Columns and rows are written by hand | The part is dragged there |
| Circuits | Each point is written by hand | The part is dragged, and its wires follow |
| Logic diagrams | The library arranges everything | The same, and single parts can be dragged to another place |
| Geometry | The numbers of a point are written by hand | The point is dragged, and the construction follows |
| Sets | A word is moved in the text | It is dropped into another set |
| Mind maps | Lines are moved and indented by hand | A concept is dropped on another one, with its branches |
| Editor | Each line begins at the left | A new line stands as far in as the one before |

## What it looks like

![A motor is dragged and its wires follow](design/circuit.png)

![An animal goes into another set](design/sets.png)

![A gate with a place of its own](design/logic.png)

## What you decide

| Point | What it means |
|---|---|
| Dragging in drawings | Decided on 2026-12-31. Palettes for new parts are not included. |

## Terms and idea explained

- **Petri net:** a drawing of places with tokens, and of transitions that move the tokens.
- **Commutative diagram:** objects and arrows in mathematics, where different ways lead to the same result.
- **Latch:** two gates that feed each other and so remember one value.

Example: Mira builds a circuit from a text. The motor stands too near to the light, so they drag it to the right. Both wires grow with it,
and the line of the motor in the text has new numbers.

## Status

| Step | State | Deviation |
|---|---|---|
| Eight kinds of drawings and their tests | done | None |
| Six pages in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Text and drawing never say different things. | `DRP-001` |
| What is connected stays connected. | `DRP-020` |
| A construction stays right. | `DRP-041` |
| Everything works without a mouse. | `DRP-001`, `DRP-053` |

## The contract in prose

The drawing says which parts can be moved, and in which steps or onto which other parts. The view follows the pointer and tells the
application at the end how far the part went, or where it landed. The application asks the kind of drawing which bytes of the text that
changes, writes them as one step of undo, and draws the text anew.

Drawings whose places follow from the order of their lines cannot be dragged: tables with relations, processes, proofs, syntax
diagrams, quantum circuits and timing diagrams. They are changed by their text.
