# Charts and plans that understand fingers

## In short

On a phone or tablet, users zoom a chart with two fingers and hold a finger on it to read a value. Pages with charts still scroll.

## What changes

| Topic | Before | After |
|---|---|---|
| Two fingers on a chart | Moved it | Zoom it around the place between the fingers |
| Two fingers on a plan | Moved it | Step from months to weeks to days |
| A finger that rests | Nothing | Shows the value, which follows the finger |
| A finger that goes up on a chart | Was caught by the chart | Scrolls the page |
| Ends of bars in a plan | As large as a row | As large as a row, which is at least 44 points on touch |

## What it looks like

![A finger held on a chart](design/hold.png)

## What you decide

| Point | What it means |
|---|---|
| Holding shows, tapping selects | A tap keeps its meaning from the desk. |
| Plans change in steps | Their columns are days, weeks, months or quarters, nothing between. |
| Tables have no gesture for holding | A menu for a held row can follow later. |

## Promises

| Promise | Kept by |
|---|---|
| Every gesture has a button or key that does the same. | `TCH-031` |
| A chart never traps the page. | `TCH-020` |
| Nothing that mouse and keyboard do is lost: each gesture is only one more way. | `TCH-031` |

## The contract in prose

Two fingers zoom around the place between them and move the content while they do. Views whose scale has steps take one step for each
1.4 times that the fingers spread. A resting finger shows what a mouse shows at that place, with a light tick, and leaves it there when
it lifts. One finger that starts upwards belongs to the page, one that starts sideways to the chart. Where touch is in use, rows and the
grips of bars are at least 44 points high and wide.
