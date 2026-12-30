# Draw quantum circuits

## In short

Applications show quantum circuits as they stand in papers. They list the steps; the library finds the places.

## What changes

| Topic | Before | After |
|---|---|---|
| Quantum circuits | Not available | Gates, controls, measurements, results, prepared states |
| Order in a circuit | Not available | Frames with names, dividing lines, brackets, dots for parts left out |
| Names | Not available | Plain text or formulas in the notation of TeX |

## What it looks like

![An error is found and turned back](design/errors.png)

![A single question to a function](design/oracle.png)

![From a list of steps to the drawing](diagrams/flow.toml)

## What you decide

| Point | What it means |
|---|---|
| Nothing is simulated | The drawing shows a circuit, not what comes out of it. |
| No OpenQASM | The only known reader for Rust can be made to end the whole program by bad input. |
| Limits | 100 wires and 2,000 steps; more are refused. |

## Terms and idea explained

- **Qubit:** the smallest unit of a quantum computer; a single line.
- **Bit:** a plain 0 or 1, such as a result; two lines.
- **Gate:** a step that changes qubits; a box with its name.
- **Control:** a dot on another wire; the step happens only where that wire is 1, or 0 for an open dot.

Example: Mia opens the teleportation. She sees which two steps make the shared pair, and that the two results decide
which gates act on the last qubit.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications with quantum circuits | List the wires and the steps in their order. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Steps never lie on each other. | `QCI-030` |
| A frame encloses its own steps only. | `QCI-012` |
| A measured wire looks different from a qubit. | `QCI-020` |
| Every step says what it acts on. | `QCI-040` |

## The contract in prose

The application names the wires from above to below and lists the steps in the order in which they happen. Each step
moves as far to the left as its wires allow. What a wire carries follows from the steps: a measurement turns it into
bits, a prepared state begins it anew.

Frames, brackets and dividing lines give the parts of a circuit their names. A user zooms, moves and selects as in every
drawing. A selected step says what it is, on which wires it acts and what controls it.
