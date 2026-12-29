# Trend lines, notes on a chart and growth from a common start

## In short

People see where a course is going, write down why something happened, and compare large and small things from the same start.

## What changes

| Topic | Before | After |
|---|---|---|
| Direction | To be guessed | A straight line or a running mean from the library |
| Reasons for a peak | Outside of the chart | A numbered note at the value |
| Lines of different size | Small ones look flat | Change in percent since a chosen start |

## What it looks like

![Trend](design/trend.png)

![Notes](design/notes.png)

![A new note](design/new-note.png)

## What you decide

| Point | What it means |
|---|---|
| Notes are kept by the application | The library shows and collects notes; the application stores them. |
| A deleted note is gone | The library asks no question; the application can put it back. |

## Terms and idea explained

- **Running mean:** the mean of the last values, such as of 14 days.
- **Index chart:** lines that show the change in percent since one start.

Example: a line that goes from 40 to 50 and one that goes from 800 to 1000 both show plus 25 percent.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Notes can be written, read and deleted without a pointer. | `NOT-010`, `NOT-011` |
| A trend never changes on its own. | `NOT-001` |
| A comparison without a meaning is refused, such as growth from zero. | `NOT-023` |

## The contract in prose

A trend is a series of its own, computed from another one: a straight line through all values, or the mean of a number of values. It has
the color of its series and another pattern. New data need a new trend.

A note belongs to one value. Its number stands at the value, its text in a list below the chart, and the tooltip says it too. If the
application allows it, the user adds a note at the current value and deletes notes; the application hears of both. A chart has at most
200 notes of 500 characters. A note whose value is not in the chart stays in the list.

The index chart shows each line as the change in percent since the start. A press on a value makes its place the new start. Lines that
are zero or negative there are refused, because no change can be told from them.
