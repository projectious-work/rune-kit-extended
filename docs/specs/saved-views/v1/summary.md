# Arrangements of a table under a name

## In short

Users save how they arranged a table under a name and come back to it with one press. The application stores the list.

## What changes

| Topic | Before | After |
|---|---|---|
| Return to an arrangement | Set it up again | One press on its name |
| Changes | Not visible | A point at the name, with “Update” and “Discard changes” |

## What it looks like

![Views with a change](design/views.png)

## What you decide

| Point | What it means |
|---|---|
| Changes are not saved on their own | The user decides each time. |
| The application stores | Without that the views are gone when it closes. |
| Views for everyone | The application marks them as fixed; users can only choose them. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that offer views | Store the list, and change it on each event. |

## Promises

| Promise | Kept by |
|---|---|
| No view is deleted by a single press. | `SVV-011` |
| A view of an older version of the application still works. | `SVV-012` |

## The contract in prose

A view holds the order, filters, conditions, groups and columns of a table. The user chooses one, and the table changes.
If the user then changes the table, the view shows it.
