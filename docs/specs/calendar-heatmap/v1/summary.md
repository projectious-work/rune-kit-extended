# A year as a calendar in colors

## In short

People see the rhythm of a year at a glance: each day is a small square, and its color shows the value.

## What changes

| Topic | Before | After |
|---|---|---|
| Values per day | A line with 365 points | A calendar that shows weekdays, weeks and months |
| Days without a value | A gap in the line | A hollow square with a dot |

## What it looks like

![A year](design/year.png)

![A year in a narrow window](design/narrow.png)

![Reading a day](design/read.png)

## What you decide

| Point | What it means |
|---|---|
| Weeks in several rows | A year goes into two or more rows, so that nobody has to scroll. |
| Small squares on a phone | A touch picks the day under it and its value is named; the table is there for exact reading. |

## Terms and idea explained

- **Heatmap:** a picture in which color stands for a number.
- **Middle of a scale:** a value, such as a target, from which two colors go in two directions.

Example: a shop that is closed on Sundays has a row of hollow squares, and strong Saturdays stand out as a dark row.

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
| A day without a value never looks like a small value. | `CAL-003` |
| The whole range is always visible. | `CAL-002` |
| Every value can be read in words. | `CAL-008`, `CAL-010` |

## The contract in prose

The application gives a first and a last day and the values that it knows. Each week is a column, each weekday a row, beginning on
Monday or another chosen day. The weeks go into as many rows as give the squares the largest size.

Colors go from the lowest to the highest value, or to both sides of a middle. The legend names both ends. Months have names and are
apart by a thin line; more than one year also shows the years.

Up and Down go by a day, Left and Right by a week, Page Up and Page Down by four weeks. Enter or a click reports the day. T shows the
table. More than 1830 days, values on days outside the range and a second value for one day are refused.
