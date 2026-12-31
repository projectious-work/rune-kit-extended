# Stacked bars and bars from left to right

## In short

People see how a whole is made of its parts, over the quarters of a year or the days of a month. Rankings with long names run from
top to bottom, so that the names have room.

## What changes

| Topic | Before | After |
|---|---|---|
| Parts of a whole | Bars only side by side | Bars and areas on top of each other, as values or as shares of 100 percent |
| Long names | Cut below a narrow bar | Left of the bar, with room |

## What it looks like

![Stacked bars](design/stacked-bars.png)

![Shares](design/shares.png)

![Stacked areas](design/areas.png)

## What you decide

| Point | What it means |
|---|---|
| Whole or parts | The height shows the whole well; only the lowest part can be compared exactly by eye. |
| No zoom from left to right | A chart with names from top to bottom is always shown whole. |

## Terms and idea explained

- **Stack:** bars or areas that begin where the one below ends.
- **Share:** the part of the sum of one stack, in percent.

Example: 32, 18 and 12 make a stack of 62; the first part is 51.6 percent of it.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| A hidden part leaves no gap. | `STK-003` |
| A missing value is said as missing, not as zero. | `STK-002` |
| Parts can be told apart without color. | `STK-006` |

## The contract in prose

The application gives the same series as before and says that they are stacked, as values or as shares. Each part begins where the
shown one before it ends. Values below zero hang below the zero line. Shares are refused if a value is below zero, because such a
share has no meaning. The tooltip says each value and its share; the table keeps the values.

A chart from left to right shows its categories from top to bottom in the order of the application. The arrow keys go where the eye
goes. It is always shown whole and has no zoom. Only bars and points can run that way. A name that is too long is shortened; the
tooltip and the table have all of it.
