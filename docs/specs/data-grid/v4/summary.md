# The table grows

## In short

The table gets eight additions: rows below rows, details, conditions with “and” and “or”, saved views, actions on many rows, entry into
blocks of cells, colors for values and charts from cells. Each is off until an application asks for it, and each has a contract of its own.
This contract says what changes in the table itself.

## What changes

| Topic | Before | After |
|---|---|---|
| Filters of an arrangement | A list, all have to be true | Also conditions in groups |
| Stored arrangements | Version 1 | Version 2; version 1 is still read |
| Numbers in columns that nobody can edit | At the left | At the right, as all other numbers |

## What it looks like

![The grid with its new parts](design/task-list.png)

## What you decide

| Point | What it means |
|---|---|
| Applications have to adapt one place | Who builds an arrangement field by field adds the new field. |
| An older version cannot read new arrangements | It refuses them and starts with the default arrangement. |

## Status

| Step | State | Deviation |
|---|---|---|
| Table with all additions and tests | done | None |
| Pages in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that build arrangements or queries field by field | Add the field `condition`. |
| Servers that filter for the table | Read the condition of the query. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| A table without the additions works as before. | `DGR-045` |
| Stored arrangements still work. | `DGR-009` |

## The contract in prose

The table shows, sorts, filters, edits and exports large tables. All of this stays as it was.

The arrangement of a table, which an application can store, now also holds conditions that are joined by “and” and “or”. The table
reports new steps of the user, such as opened details or a selected block, as new events. An application that does not know them ignores
them.
