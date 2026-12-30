# Every flat chart of a spreadsheet

## In short

The kinds of charts that people know from Excel can be drawn here, except those in three dimensions. New are bars to the
left, two axes, stacked and smooth lines, curved trends, pies with several rings or with their small parts beside them, and
prices without an opening. Users can choose them in the chart builder.

## What changes

| Topic | Before | After |
|---|---|---|
| Direction of bars | Up and to the right | Also to the left |
| Two measures in one chart | Two charts | Bars and a line, each with its axis |
| Trend | A straight line or a moving average | Also logarithm, polynomial, power and exponential |
| Parts of a whole | A donut | Also a full circle, several rings and small parts beside |
| Chart builder | 19 kinds | 36 kinds |

## What it looks like

![Bars to the left](design/left.png)

![Two axes](design/climate.png)

![Small parts beside](design/bar-of-pie.png)

## What you decide

| Point | What it means |
|---|---|
| No chart has depth | Depth covers values; surfaces are shown from above as contours. |
| At most two axes | Three cannot be read. |

## Terms and idea explained

- **Second axis:** a scale on the right for values with another unit
- **Trend:** a curve that is calculated from the values
- **Stacked:** each line or bar begins where the one before ends

Example: a museum shows its visitors as bars to the left and its income as bars to the right beside them, with the names
of the halls between.

## Status

| Step | State | Deviation |
|---|---|---|
| Charts, chart builder and their tests | done | None |
| Examples in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| A smooth line shows nothing beyond the values. | `SPR-004` |
| Every value is read as it was given. | `SPR-001`, `SPR-012` |
| A small part keeps its share of the whole. | `SPR-043` |

## The contract in prose

**Bars and lines.** The application says which marks are stacked, which series has the axis on the right, and which way
bars grow.

**Trends.** The library calculates the curve and says that it is calculated.

**Pies.** A circle, several rings, or a circle with its small parts beside it.

All of them have a readout, a table and keys, can be exported and work on a phone.
