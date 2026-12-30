# Pivot tables whose fields are easy to move

## In short

Fields of a pivot table float with the pointer to a visible place. One menu with words takes the place of many arrows, each function can
be chosen by name, and the list of fields can be folded away.

## What changes

| Topic | Before | After |
|---|---|---|
| Dragging a field | Nothing showed where it goes | A card floats with the pointer; the list and the exact place stand out |
| Beside each field | Up to five signs | The order or the function, and one menu |
| Average and other functions | One button that went through all of them | A list to choose from |
| Header of a value | "Amount, sum" in one line | "Amount" and small below it "Sum" |
| List of fields | Always there | Can be folded away with one button |

## What it looks like

A field on its way to the columns:

![A field on its way to the columns](design/pivot.png)

## What you decide

| Point | What it means |
|---|---|
| Arrows stand in the menu only | The lists are calmer, and moving a field without dragging takes one press more than before. |
| Folding is off until the application turns it on | Applications that place the list themselves see no new button. |

## Terms and idea explained

A **pivot table** answers questions such as "how much did each city order, paid and unpaid?". The field "city" stands on the rows,
"paid" on the columns, and the sum of "amount" is the value.

## Status

| Step | State | Deviation |
|---|---|---|
| Field list, header and tests | done | They are built before this contract is frozen, on the collecting branch for v1.0 |
| Entry in the changelog | not started | Comes with the merge |

## Data

| Data | Kept for | About people |
|---|---|---|
| Arrangement: names of columns, choices, filter values | As long as the application keeps it; the library keeps none | Only if a filter value names a person |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications whose tests press the old buttons of the field list | Press the choices of the menus instead. Going back means the old release. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Everything that dragging does also works by keyboard and touch. | `PVT-031` |
| Nothing changes before a field is dropped. | `PVT-039` |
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

Beside the table a list shows the fields. Users move them by a menu or by dragging, choose how a value is computed, sort by a
field or by a total, and remove filters. Each change is reported once with the new arrangement. A change that would exceed a limit
changes nothing and says why.

The application can keep the arrangement as a text with a version number. When it is read again, it is checked like any other. The
limits are one million rows and two million cells. The library itself stores and sends nothing.

While a field is dragged, its card floats with the pointer. Each list that can take it stands out, and a bar shows the gap it would go
into. After a choice in a menu the keyboard focus follows the field to its new place.

Headers, values and filters show only the beginning of texts that take far more work to draw than their length suggests, and at most
1,000 characters of any other. Copying and totals still use the whole values.
