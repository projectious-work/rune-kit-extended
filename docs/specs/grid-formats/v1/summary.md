# Colors, bars and signs for values, and order for wide tables

## In short

Values can have a color, a bar or a sign. Columns that belong together get a common title, and important rows stay on
top.

## What changes

| Topic | Before | After |
|---|---|---|
| Large and small values | Read each number | Colors and bars show them |
| Wrong values | Own drawing by the application | A sign with words |
| Wide and long tables | Freeze columns | Also titles above columns and pinned rows |

## What it looks like

![Formats, groups and a pinned row](design/formats-light.png)

## What you decide

| Point | What it means |
|---|---|
| The application sets the rules | Users do not build them in this version. |
| Colors compare the shown rows | They change when a filter changes. |
| At most 10 pinned rows | More would take the room of the others. |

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
| No meaning depends on color alone. | `GRF-004` |
| The value itself always stays readable. | `GRF-010` |

## The contract in prose

The application names a column and how it shows its values. A color gets stronger with the value, a bar gets longer, and
a sign stands where a rule of the application is true.

Titles stand above columns that belong together, and pinned rows stay below the header while the table scrolls.
