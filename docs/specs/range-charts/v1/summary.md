# Charts for ranges and events

## In short

A range chart shows two values of each row, such as the usual and the high duration of a request, as a hollow and a
filled point with a line between them. An event chart shows when something happened, as short lines in rows.

## What changes

| Topic | Before | After |
|---|---|---|
| Usual and high value | Two series of a point chart | One row with a hollow and a filled point and both values |
| Percentiles | Computed by the host | Computed from raw values, if wanted |
| Single events | Points in a chart | Rows of short lines |

## What it looks like

![Ranges](design/requests.png)

![Ranges on a phone](design/requests-phone.png)

![Events](design/events.png)

## What you decide

| Point | What it means |
|---|---|
| The scale begins at zero | Lengths can be compared by eye. |
| The names of the points | The application says what hollow and filled mean, for example half and 95 of 100. |

## Terms and idea explained

- **Percentile:** the value that a given share of all values does not exceed
- **Range:** the way from the hollow to the filled point; a long line means that the values differ much
- **Event:** something that happened at one moment

Example: half of all searches take less than 200 milliseconds, but 5 of 100 take more than 1,800. The hollow point
stands at the left and the filled one far at the right, so the search is quick for most people and slow for a few.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Rows on one scale can be compared. | `RGC-001`, `RGC-007` |
| A missing value is named as missing. | `RGC-005` |
| No event is lost silently. | `RGC-011` |

## The contract in prose

**Ranges.** Each row has a name, a hollow point, a filled point and both values as text. The scale stands below the
rows or is left out, so that a single row fits into a list.

**Events.** Each row has a name and one short line for each event on a scale of time or numbers.

Both have a readout, a table and keys, and work on a phone.
