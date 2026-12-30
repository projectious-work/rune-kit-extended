# Draw circuits and logic gates

## In short

Applications show circuit diagrams and logic diagrams in the calm look of a textbook. Logic diagrams arrange
themselves and show which signals are 1.

## What changes

| Topic | Before | After |
|---|---|---|
| Logic gates | Not available | Eight gates and blocks such as flip-flops, arranged by the library |
| Values on the wires | Not available | 0, 1 or not known, worked out from the inputs |
| Circuit diagrams | Not available | 32 kinds of parts on a grid, with names, values and arrows |
| Symbols | Not available | IEC and those of the United States, changed at any time |

## What it looks like

![An adder that works](design/page.png)

![How an input changes the drawing](diagrams/flow.toml)

## What you decide

| Point | What it means |
|---|---|
| Circuits are not arranged by themselves | The application says where each part stands, as on squared paper. |
| Nothing is calculated in circuits | Currents and voltages are texts that the application gives. |
| Limits | 400 gates, 500 parts of a circuit; more are refused. |

## Terms and idea explained

- **Gate:** a small part that turns inputs of 0 and 1 into one output, for example AND.
- **Latch:** two gates that feed each other and so remember a value.
- **IEC:** the international norm; its gates are rectangles with a sign.

Example: Ben turns the inputs A and B of an adder to 1. The wire to the carry becomes blue and thick, and the digit
beside it changes to 1.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications with logic diagrams | Name the gates and where each input comes from. |
| Applications with circuits | Give each part its place on the grid and draw the wires between them. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Two signals never run on one line. | `CIR-020` |
| A dot shows every joint, and only joints. | `CIR-040` |
| A latch remembers its value. | `CIR-011` |
| What is 1 is not told by color alone. | `CIR-023` |

## The contract in prose

For a logic diagram the application names the inputs, gates, blocks and outputs and says which signal goes where. The
library puts them into columns, leads the wires and works out the values. When an input changes, the application says
so, and the drawing follows.

For a circuit the application places each part on a grid, with a name and a value, and draws the wires through grid
points. Where a wire ends on another one, they are joined, and a dot shows it.

A user zooms, moves and selects as in every drawing. A selected part says what it is, its value and its neighbors.
