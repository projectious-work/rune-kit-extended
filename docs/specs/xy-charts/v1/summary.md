# XY charts and a function plotter

## In short

A chart with two number axes shows points, curves and functions, and users can move and zoom it. Formulas can be written
as text. Arrows and streamlines show currents.

## What changes

| Topic | Before | After |
|---|---|---|
| Functions | A list of points from the application | The function itself, computed again for each zoom |
| Formulas | Not possible | A text such as `2 sin(x) + 1` |
| Curves that go back | Not possible | Any order of points, and curves by a parameter |
| Single values and shares | Bars or points | Stems and cumulative shares |
| Currents and fields of force | Not possible | Arrows and streamlines |

## What it looks like

![Functions](design/waves.png)

![Streamlines](design/streams.png)

## What you decide

| Point | What it means |
|---|---|
| Formulas only compute | They know numbers, variables and 20 functions, and nothing of the application. |
| No second vertical axis | Two scales in one picture suggest relations that are not there. |
| What was left out of Matplotlib | Wind barbs, grids of triangles and rare axes; the overview lists them. |

## Terms and idea explained

- **Function:** a rule that gives one value for each number
- **Pole:** a place at which a function grows without end, such as `1/x` at zero
- **Parameter:** a number that runs along a curve, such as the angle on a circle
- **Cumulative share:** which part of all values is not larger than a value
- **Streamline:** the way that something light would take in a current

Example: a workshop measures how far a spring stretches. The points and the law `0.42 x + 1.5` stand in one picture, and
zooming in shows how far each point lies from the line.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| No line where a function has no value. | `XYC-011` |
| A formula cannot do anything but compute. | `XYC-021` |
| Every point can be read without the picture. | `XYC-060`, `XYC-071` |

## The contract in prose

**Points and curves.** Pairs of numbers in any order become signs, lines, steps or stems. Axes can be logarithmic, cross
at zero and count in parts of π.

**Functions.** The application gives a function, or a text that becomes one. It is drawn anew for the part that is shown,
with gaps at poles and jumps.

**Moving.** Dragging moves the plane; the wheel, two fingers, buttons and keys zoom.

**Currents.** A grid of vectors becomes arrows or streamlines.

All of them have a readout, a table and keys, and work on a phone.
