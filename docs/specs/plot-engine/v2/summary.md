# Axes that can be read at a glance

## In short

Below a chart now stands "16 Feb" and not "2026-02-16". The year appears once. Long spans show months or years. Large numbers have
groups, such as 300,000.

## What changes

| Topic | Before | After |
|---|---|---|
| Days | 2026-02-16 at every line | 16 Feb; the year at the first label and at a new year |
| Long spans | Every 10, 20 or 50 days | The first day of a month or a year |
| Large numbers | 300000 | 300,000, or 300.000 in German |
| On a phone | Often one label | Three labels |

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

## The contract in prose

The engine draws lines, areas, bars and points with their axes. All of this stays as it was. New is where the lines of a time axis
stand and what is written below them. Up to two weeks apart they stand as before. Wider apart they stand at the first day of a month
or of a year. The text says as much as the distance needs: a time of day, a day, a month or a year.
