# Write circuits, particles, geometry and sets as text

## In short

Six kinds of drawings can now be written as text: circuits, logic diagrams, Feynman diagrams, quantum circuits, figures of geometry and
diagrams of sets. The text stands beside the drawing, each change shows at once, and help and suggestions explain what can be written.

## What changes

| Topic | Before | After |
|---|---|---|
| Circuits and logic | Only to look at and to switch | One line for each part, gate and wire |
| Feynman diagrams, quantum circuits | Only to look at | Points, particles, wires and steps as text |
| Geometry and sets | Only to look at | Points, lines and measures as text, functions as formulas |
| Other applications | Had to build each drawing in code | Can read and write a text |

## What it looks like

![A circuit while a part is added](design/circuit.png)

![Functions on the axes of a school book](design/curves.png)

![A Feynman diagram in the dark](design/feynman.png)

## What you decide

| Point | What it means |
|---|---|
| Own notations with the words of each field | They are short, but files of SPICE or OpenQASM cannot be read. |
| Dragging comes later | These drawings are changed by their text for now. |

## Terms and idea explained

- **Notation:** the way in which a drawing is written as text, such as `R1 resistor 0, 0 -> 4, 0`.
- **Gate:** a part of a logic diagram that makes one signal from others, such as `and`.

Example: Mia writes `curve sin(x) from -3 to 3`, and the wave appears on the axes.

## Status

| Step | State | Deviation |
|---|---|---|
| Six notations and their tests | done | None |
| Four pages in the gallery | done | None |
| Dragging in these drawings | not started | It follows in a package of its own |

## Promises

| Promise | Kept by |
|---|---|
| Nobody has to know the notation by heart. | `FTX-020`, `FTX-022` |
| A wrong text says where and why. | `FTX-003` |
| A written drawing is read as the same one. | `FTX-002` |
| Every change can be taken back. | `FTX-040`, `FTX-041` |

## The contract in prose

Each of the six kinds of drawings reads a text and writes one. What it has written, it reads as the same drawing. A text that it cannot
read is refused with the place and the cause, and the application shows the last drawing. For any place of the caret it offers the words,
names and numbers that can stand there, in English or German.

The application owns the text. When a button changes an input of a logic diagram, the library says which place of the text changes, so
that the user can take the step back. A latch keeps what it remembers.
