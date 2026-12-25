# Tables that total rows by freely chosen fields

## In short

Users decide by which fields a long list is totalled, for example amounts per city and customer. They move fields between rows,
columns and values, read totals on every level and open a total to get the rows behind it.

## What changes

| Topic | Before | After |
|---|---|---|
| Totals of a list | Groups with totals inside the data grid, in rows only | Totals in rows and columns at once |
| Arrangement | Set by the application | Chosen by the user, by button or by dragging |
| Rows behind a total | Searched by hand | Reported with one key press |

## What it looks like

![Pivot table with its fields](design/pivot.png)

## What you decide

| Point | What it means |
|---|---|
| Totals stand before their parts | A city comes first with its total, then its customers; the grand total comes last. |
| Totals cannot be hidden | An option for that is left for later. |
| No percentages and no months | The application can add a column "month"; percentages of totals are missing in this version. |
| Filters can only be removed | Choosing filter values in the field list comes later. |
| Rows with a proposed change are not marked | A total has no single row that waits; the data grid marks them. |
| Rows must be in memory | Lists that are loaded page by page cannot be totalled. |
| New texts | An application that lists every text of the library itself has to add the new ones, or it no longer compiles. |

## Terms and idea explained

A **pivot table** answers questions such as "how much did each city order, paid and unpaid?". The field "city" stands on the rows,
"paid" on the columns, and the sum of "amount" is the value. If "paid" moves to the rows, the same numbers answer another question,
and nobody has to calculate again.

Example: the average of a total is the average of all its orders, not the average of the averages below it.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## Data

| Data | Kept for | About people |
|---|---|---|
| Arrangement: names of columns, choices, filter values | As long as the application keeps it; the library keeps none | Only if a filter value names a person |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that list every text of the library | Add the new texts, or use the default for the rest. Going back means removing them. |
| Applications that keep an arrangement | Keep it as the library writes it. After going back to an older release it cannot be read and is set up anew. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Every total is computed from the rows themselves. | `PVT-007` |
| Sums are exact or refused, never rounded. | `PVT-006` |
| No rows is shown as empty, not as zero. | `PVT-008` |
| Opening a total gives exactly its rows. | `PVT-024` |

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
