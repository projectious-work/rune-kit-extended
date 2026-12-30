# Totals get a calmer ground

## In short

Totals and the titles of groups in a table stood on a strong gray. It looked as if somebody had selected these rows. They now stand on
the light ground that the head of a table has too, and their bold numbers still make them easy to find.

## What changes

| Topic | Before | After |
|---|---|---|
| Ground of totals and titles of groups | A strong gray, like a selected row | A light gray, like the head of the table |
| Themes that set this color themselves | It applies | It still applies, nothing changes |

## What it looks like

![A pivot table whose rows of cities have a very light ground and bold numbers](design/totals.png)

The picture also shows grouped numbers and Yes or No instead of true or false. They come from other
contracts and are no part of this version.

## What you decide

| Point | What it means |
|---|---|
| New default color | Tables with totals look a little different after the update. |

## Promises

| Promise | Kept by |
|---|---|
| The text of a total stays easy to read on its ground, in light and dark. | `TCS-006` |
| A theme can still set the color itself. | `TCS-004` |

## The contract in prose

The library describes its look in design values with names, for example the color of a grid line or the height of a row. Each
value has a sensible default, taken from the look of the application. Whoever writes a theme can replace any of them. A
document lists all values, and a check makes sure that the list is complete. For each group of values there is a sample page.

This version changes one default: the color behind totals and titles of groups. All other values, among them the five colors of charts
from the version before, stay as they are.
