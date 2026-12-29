# More about a row, below the row

## In short

A row can open and show more about itself below it. What stands there is up to the application.

## What changes

| Topic | Before | After |
|---|---|---|
| More about a row | A panel beside the table | Also directly below the row |
| On a phone | No room for a panel | The details use the whole width |

## What it looks like

![Details on a phone](design/details-narrow.png)

## What you decide

| Point | What it means |
|---|---|
| Details have no fixed height | They are as high as their content. |
| The arrow keys pass them | Tab goes into them. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| All | Nothing; a table without the new call stays as it is. |

## Promises

| Promise | Kept by |
|---|---|
| Details stay with their row. | `DTR-004` |
| They never scroll out of sight sideways. | `DTR-006` |

## The contract in prose

The application gives the table a function that draws the details of a row. The table shows a sign at each row, opens
and closes the details and tells the application which are open.
