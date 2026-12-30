# Pivot tables that stay quick with prepared texts

## In short

Prepared texts from a stranger in the headers of a pivot table can no longer freeze the window, and a stored arrangement can no longer
hold thousands of filters.

## What changes

| Topic | Before | After |
|---|---|---|
| Slow texts in headers and filters | Drawn, however long it takes | Shown up to their beginning |
| Stored arrangement | Any number of filters and values | At most 256 filters and 100,000 filter values |

## What it looks like

As before:

![Pivot table with its fields](design/pivot.png)

## What you decide

| Point | What it means |
|---|---|
| Applications cannot change the limits | They are the same as in the data grid and stand far above everyday tables. |
| Everyday text can be shortened in a very large window | Hundreds of headers in view in Tibetan, Shan, Khmer or Burmese exceed the measure; the later ones then show only their beginning. |

## Terms and idea explained

A **pivot table** answers questions such as "how much did each city order, paid and unpaid?". The field "city" stands on the rows,
"paid" on the columns, and the sum of "amount" is the value.

## Status

| Step | State | Deviation |
|---|---|---|
| Limits and their tests | done | They are built before this contract, because the test found the gap late |
| Entry in the changelog | done | None |
| Security test of the release | done | Passed on 2026-12-30 on the code that is on `main` |

## Data

| Data | Kept for | About people |
|---|---|---|
| Arrangement: names of columns, choices, filter values | As long as the application keeps it; the library keeps none | Only if a filter value names a person |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that store arrangements above the limits | Reduce the filters; such an arrangement is refused. Going back means doing nothing. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Prepared texts cannot stop the window, and the values stay complete. | `PVT-029` |
| An arrangement above a limit is refused, and the old table stays. | `PVT-013` |
| Every total is still computed from the rows themselves. | `PVT-007` |

## The contract in prose

The pivot takes the rows, columns and filters of the data grid. An arrangement says which fields stand on rows, which on columns,
which values are computed and which filters apply. A field stands only once on rows or columns.

Values can be counted, added, averaged, or reduced to the smallest, the largest or the number of different ones. Missing values are
left out; as members of a row or column they form a group of their own. Each total is computed from the rows it covers. Sums are
exact, and one that is too large is an error. Combinations without rows stay empty. Exchanging rows and columns exchanges the
table.

The headers stay in place while the values scroll, and only the visible part is built. A group can be folded; its number does not
change. One cursor moves over values and headers by keyboard. Enter on a value reports the rows behind it. Copying gives a table
for a spreadsheet, in which texts that look like formulas are made harmless.

Beside the table a list shows the fields. Users move them by buttons or by dragging, choose how a value is computed, sort by a
field or by a total, and remove filters. Each change is reported once with the new arrangement. A change that would exceed a limit
changes nothing and says why.

The application can keep the arrangement as a text with a version number. When it is read again, it is checked like any other. The
limits are one million rows and two million cells. The library itself stores and sends nothing.

New is that headers, values and filters show only the beginning of texts that take far more work to draw than their length suggests,
and that filters of an arrangement have a limit. Of any other text they show at most
1,000 characters. Copying and totals still use the whole values.
