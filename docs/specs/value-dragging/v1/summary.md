# Change a value of a chart or a place on a map by dragging it

## In short

People take the end of a bar, a point of a line, the value of a gauge or a place on a map and drag it where they want it. The application
gets the new value. It works with the mouse, a finger and the keyboard.

## What changes

| Topic | Before | After |
|---|---|---|
| A value in a chart | Changed in the table only | Also dragged in the chart |
| A place on a map | Changed in the table only | Also dragged on the map |
| Applications | Show data | Can let the user change data in the view, and refuse a change |

## What it looks like

![A bar on its way](design/bar.png)

![A gauge](design/gauge.png)

![The handle for a finger](design/handle.png)

![A place on a map](design/map.png)

## What you decide

| Point | What it means |
|---|---|
| Off until the application asks | No chart that exists today changes. |
| The application decides | It can refuse a value; the chart then shows its data again. |
| Some charts stay as they are | Parts of a whole, computed values and live data cannot be dragged. |

## Terms and idea explained

- **Handle:** the ring around a chosen value that a finger pulls.
- **Step:** the smallest change by a drag, such as 5. It depends on how large the chart is drawn, and it is never finer than the data.

Example: a bar stands at 420. Mia drags it up, and the box beside it says 455. She lets go, and the table says 455 too.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Charts and maps with tables in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| A page that is scrolled changes no value. | `DRV-030` |
| Everything works with the keyboard. | `DRV-012`, `DRV-043` |
| Values read as if somebody had typed them. | `DRV-010`, `DRV-011` |
| The application has the last word. | `DRV-002`, `DRV-003` |

## The contract in prose

An application that wants its values to be moved gives the view a handler. The view then shows an open hand where the mouse would take a
value. While the user drags, the chart shows the value on its way and a box says it. When the user lets go, the application gets what was
moved, the old value and the new one. It changes its data or does nothing; the view shows its data in both cases.

With the keyboard the user goes to a value with the arrow keys, as before, and changes it with Alt and an arrow key. If an item has two
values, such as a goal with its target, Shift stands for the second one.

A finger taps a value first. The value then has a ring with arrows, and only this ring moves it. So a page can be scrolled and a chart
moved with a finger that touches it anywhere else.

Bars, lines, areas and the values of special charts change in one direction. Points over an axis of numbers and places on a map go in both.
