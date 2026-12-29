# Fill, copy and check blocks of cells

## In short

Users select a block of cells and fill, copy, paste or empty it, as they know it from a spreadsheet. The application
checks each value. There are no formulas.

## What changes

| Topic | Before | After |
|---|---|---|
| Select | Whole rows | Also blocks of cells |
| Enter many values | Cell by cell or by paste | Fill down, fill right, or drag the corner |
| Check | Only the kind of value | Rules of the application, with the reason in words |

## What it looks like

![A selected block](design/block-light.png)

## What you decide

| Point | What it means |
|---|---|
| All or nothing | If one value of a step is refused, none is entered. |
| Fills go on by their step | 10 and 20 are followed by 30; words are repeated. |
| On a phone | A button starts the block, because dragging scrolls. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications with rules for values | Give the function that checks a value. |

## Promises

| Promise | Kept by |
|---|---|
| Decimal numbers stay exact. | `RGE-001`, `RGE-006` |
| A refused value is never entered in part. | `RGE-015` |

## The contract in prose

The user selects a block by dragging, or by Shift and the arrow keys. A bar below says how many cells it has and what
they add up to.

Filling goes on with the step of the first values. Every step reaches the application as one proposal and is taken back
as one.
