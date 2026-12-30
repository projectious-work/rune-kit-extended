# Axes that can be read at a glance

## In short

Below a chart now stands "16 Feb" and not "2026-02-16". The year appears once. Long spans show months or years. Large numbers have
groups, such as 300,000. Every label has a small mark at its place and stands exactly there. Lines are stronger, and dashes stay where
they are when the chart is moved.

## What changes

| Topic | Before | After |
|---|---|---|
| Days | 2026-02-16 at every line | 16 Feb; the year at the first label and at a new year |
| Long spans | Every 10, 20 or 50 days | The first day of a month or a year |
| Large numbers | 300000 | 300,000, or 300.000 in German |
| On a phone | Often one label | Three labels |
| Marks | Between categories only, pointing into the plot | At every label, pointing out of the plot |
| Labels at the edge | Pushed inward, beside their line | At their line; there is room for them |
| Distance of labels | 8 points on the left, 2 below | 8 points at both axes |
| Lines | 1.5 points wide, axes 1 | 2.25 points wide, axes 1.25 |
| Dashes and dots | Ran along the line when the chart moved | Stay at their data; dots are round |
| Text over data | A white box | No box; dark or light by the color below |
| Negative numbers | A hyphen: -20 | A minus sign: −20 |

## What it looks like

![Short times](design/times.png)

## What you decide

| Point | What it means |
|---|---|
| Own texts stay | An application that writes its own labels sees no change. |
| World time | Days begin at midnight in UTC, as before. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| A long span shows the starts of months or years. | `PLE-006` |
| The year stands where it is needed and nowhere else. | `PLE-007` |
| A number has no decimals that say nothing. | `PLE-008` |
| Every label stands at its mark. | `PLE-046`, `PLE-047` |
| Dashes do not wander, and lines are strong enough. | `PLE-048` |
| No box lies behind a text. | `PLE-049` |

## The contract in prose

The engine draws lines, areas, bars and points with their axes. All of this stays as it was. New is where the lines of a time axis
stand and what is written below them. Up to two weeks apart they stand as before. Wider apart they stand at the first day of a month
or of a year. A small mark at the axis shows which place a label means, as in the plots of Matplotlib. The text says as much as the distance needs: a time of day, a day, a month or a year.
