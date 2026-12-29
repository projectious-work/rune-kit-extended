# A chart from the columns of a table

## In short

The user chooses a kind of chart and a column for each of its parts and sees the chart at once. No formula and no code
are needed, and the application can store the choice.

## What changes

| Topic | Before | After |
|---|---|---|
| Choosing a chart | The developer decides | The user chooses kind and columns |

## What it looks like

![Chart builder](design/bars.png)

![On a phone](design/narrow.png)

![A missing choice](design/gap.png)

## What you decide

| Point | What it means |
|---|---|
| At most 60 places and 12 series | More cannot be told apart; the builder says so instead of drawing. |
| The application stores the recipe | The library writes no file. |

## Terms and idea explained

- **Recipe:** what the user chose: the kind of chart and a column for each part
- **Role:** what a column does in the chart, such as the axis, the values or the series

Example: from 240 orders the user chooses Bars, Region, Amount, Product and Mean, and sees the mean amount of each
product in each region.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want these charts | Switch on the Cargo feature `charts-special` |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Nothing is left out silently. | `CBU-004` |
| The same recipe gives the same chart. | `CBU-002` |
| Only fitting columns are offered. | `CBU-003` |

## The contract in prose

**Data.** The application gives a table with columns of numbers, times or names.

**Choices.** The user chooses the kind of chart and a column for each part. The chart follows at once. Several rows at
one place become their sum, mean, smallest, largest or count.

**What is missing.** Rows without a place or value are left out and counted. If a choice is open or a column has too
many names, one sentence says so.

**Storing.** The application can store the choices and load them later.
