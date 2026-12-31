# A chart from the selected cells

## In short

Users select cells, press “Chart” and see them as bars. The application decides where the chart stands.

## What changes

| Topic | Before | After |
|---|---|---|
| Numbers as a picture | Built by each application for fixed data | For any selected cells |

## What it looks like

![A chart of three cells](design/page-budget-light.png)

## What you decide

| Point | What it means |
|---|---|
| Always bars | They fit names and numbers of any kind. The application can change it. |
| At most 1,000 rows and 8 columns | More could not be read. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that offer it | Show the chart that the table hands over. |

## Promises

| Promise | Kept by |
|---|---|
| Each bar has the value of its cell. | `CFC-001` |

## The contract in prose

The table looks for the numbers in the selected cells and for the column that names them, and describes a chart. The
application draws it with the charts of the library.
