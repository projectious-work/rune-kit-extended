# Tables that stay readable

## In short

No text runs into the cell beside it any more, and the user pulls the columns of every table as wide as they like.

## What changes

| Topic | Before | After |
|---|---|---|
| Tables in the place of a chart or map | A long name ran into the number beside it | It ends with "…"; the whole text shows when the pointer rests on it |
| More rows or columns than fit | Cut off without a sign | The edge fades where more is hidden |
| Width of the columns | Could be changed in data grids only | Can be changed in every table with titles |
| Narrow windows | Columns became too narrow to read | The table keeps readable columns and scrolls sideways |
| Gallery | In narrow windows a table of values lay over its chart | It stands below the chart |

## What it looks like

![A long name in the table of a chart](design/columns.png)

## What you decide

| Point | What it means |
|---|---|
| Shortened, not wrapped | Chosen here because all rows stay equally high, which long tables need to scroll fast. |
| Columns of time keep one width | In plans, resources and capacity the days and weeks are an axis; they all have to be equally wide. |

## Terms and idea explained

- **Edge of a column:** the thin line at the end of its title, which the user pulls.

Example: Ana reads the table of a chart whose first column holds long product names. They pull its edge until the names fit, and press
twice on it when they want the old width back.

## Status

| Step | State | Deviation |
|---|---|---|
| All tables with their tests | done | None |
| Trial on a real phone and in Safari | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| No text stands over another one. | `TCW-001`, `TCW-002` |
| Every column can be changed. | `TCW-010`, `TCW-020` |
| It works without a mouse. | `TCW-012` |

## The contract in prose

A table gives each column the room for its title and its first values. What is longer ends with three points and shows whole when the
pointer rests on it. At the end of each title stands an edge: the user pulls it, moves it with the arrow keys, or presses it twice to get
the first width back.
