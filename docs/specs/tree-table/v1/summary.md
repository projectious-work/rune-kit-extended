# Rows below rows

## In short

A table can show rows below other rows, such as tasks below phases. Rows open and close, sums stand beside the upper
rows, and a search never tears a hit out of its place.

## What changes

| Topic | Before | After |
|---|---|---|
| Data in levels | Only groups by the value of a column | Any row can stand below another one |
| Search | Hits only | Hits with the rows above them |

## What it looks like

![A table of tasks as a tree](design/tree-light.png)

## What you decide

| Point | What it means |
|---|---|
| Upper rows without a hit stay visible | They are gray and are not counted. |
| No moving by hand | Rows cannot be dragged below another row in this version. |
| Up to 64 levels | Deeper data show an error. |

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
| A hit is never shown without its place. | `TRT-002` |
| Wrong data never freeze the window. | `TRT-004` |

## The contract in prose

The application tells for each row which row is above it. The table orders them, indents them and shows a sign to open
and close them. Closed rows stay closed while the user sorts and searches.
