# An overview below a chart, and charts with one zoom

## In short

People zoom into a long course without losing their place, and compare several charts over the same time.

## What changes

| Topic | Before | After |
|---|---|---|
| Long courses | Zoom without knowing where one is | A strip with all data and a window on the shown part |
| Several charts | Each has its own zoom | One zoom for all, and a common line at the pointer |

## What it looks like

![Overview](design/overview.png)

![Overview in a narrow window](design/overview-narrow.png)

![Two charts, one zoom](design/group.png)

## What you decide

| Point | What it means |
|---|---|
| Off by default | An application turns the overview on where it is useful, because it takes height. |
| Same kind of axis | Only charts with the same kind of x axis can share a zoom. |

## Terms and idea explained

- **Overview:** a small picture of all data below the chart.
- **Window:** the part of the data that the chart shows.

Example: in visits of two years, the window stands on four months; dragging it moves the chart above.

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
| Everything that the pointer does also works by keyboard. | `RNG-010` |
| The window never leaves the data. | `RNG-003` |
| The same time stands at the same place in all charts of a group. | `RNG-022` |

## The contract in prose

The overview shows all data in a strip as wide as the chart. The window in it has two edges and a middle; each can be dragged, and each
is a control for the keyboard with a name and a value. A press beside the window brings it there. The chart follows at once, and the
application hears of the result once, when the hand lets go.

A group holds several charts. Zoom, movement, selection and reset in one happen in all, and a thin line shows in each where the pointer
is in one of them. The plots begin and end at the same place, whatever numbers stand beside them. A group without a chart or with
different kinds of axes is refused.
