# Charts that leave the data in front

## In short

On a phone the tools of a chart stand in the line of its title, so the chart gets more room. The legend has no gray boxes any more. A
label at a line, such as "Target", covers no data. Numbers and days are written as people read them. Lines and
points no longer begin on the axis.

## What changes

| Topic | Before | After |
|---|---|---|
| Tools on a phone | A line of their own | Beside the title: the table, and three points for the others |
| Legend | Gray boxes | Sign and name; a hidden line is paler and struck through |
| Label at a line | Could lie on a bar | At a free place, or in the description only |
| Numbers and days | 300000, 2026-02-16 | 300,000 and 16 Feb 2026 |
| Several series of bars | A sign on every bar | Full, pale with an outline, striped |
| Room beside the data | None | 5 % of the width; bars and areas still stand on zero |
| Axis titles | 14 points from their labels | 4 points |
| Left edge | Legend and axis title further right | Title, legend and axis title begin at one line |

## What it looks like

![On a phone](design/phone.png)

![On a desk](design/desk.png)

## What you decide

| Point | What it means |
|---|---|
| One tap more on a phone | Zoom buttons stand behind the three points. Two fingers zoom without them. |
| A label can be missing | Where a chart is full of data, the label of a line is not drawn. Its name and value stand in the description. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Title and tools share one line. | `CHT-025` |
| The legend is quieter than the data. | `CHT-026` |
| No label of a line covers data. | `CHT-021` |
| A value keeps all digits that identify it. | `CHT-008` |
| No line begins on the axis. | `CHT-027` |
| The head of a chart has one left edge. | `CHT-028` |

## The contract in prose

A chart shows lines, areas, bars and points with a title, tools, a legend, a tooltip and a table. All of this stays. New is how
these parts share the room. The tools stand at the end of the line of the title. Where they do not fit, the table stays there and a
button with three points shows the others below. The entries of the legend are still buttons that show and hide a series, and as
large as a finger needs.

A line at a value looks for a free place for its label, from the right to the left, above and below. If there is none, the
label is left out. The description of the chart names every such line in any case.
