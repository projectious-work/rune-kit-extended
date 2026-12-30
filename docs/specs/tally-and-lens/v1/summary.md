# Magnifier, ring of answers and colored lines

## In short

A ring shows each answer of a survey as a segment. In charts of points and functions, a part can stand beside the chart
in large, and users can move a magnifier. The color of a line can stand for a value such as the speed.

## What changes

| Topic | Before | After |
|---|---|---|
| Counted answers | A donut of shares with a list | A segment for each answer, names beside the ring |
| Small details in a curve | Zoom in and lose the whole | Both at once, joined by lines |
| A quick closer look | Zoom and back | A magnifier with the key L |
| A third value along a line | A second chart | The color of the line |

## What it looks like

![Ring of answers](design/tally.png)

![A part shown larger](design/detail.png)

![Color along a line](design/lap.png)

## What you decide

| Point | What it means |
|---|---|
| One part for each chart | A second part would make both too small. |
| One colored line for each chart | Two scales of colors cannot be told apart. |

## Terms and idea explained

- **Segment:** the piece of the ring that stands for one answer
- **Part shown larger:** a rectangle of the chart that is drawn a second time with more room
- **Magnifier:** a circle at the pointer that shows what is there four times as large

Example: a motor is switched on. The whole curve shows how the current rises in 200 ms, and beside it the first 14 ms show
that it rings.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Examples in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Names never cover each other. | `TAL-003` |
| The larger picture is computed, not blown up. | `TAL-012` |
| The color is said in words too. | `TAL-006`, `TAL-032` |

## The contract in prose

**Ring.** Groups of counted things in the order of the application, with an optional meaning from best to worst.

**Closer.** The application names a part of an XY chart, and the user turns on a magnifier.

**Color.** One line of a chart takes its color from its height, from a value of each point or from a rule.

All of them have a readout, a table and keys, and work on a phone.
