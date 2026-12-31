# Diagrams that can be read when they open

## In short

A large diagram used to open so small that all of it fit into its frame. On a phone nobody could read it. Now a diagram opens at a
size that can be read and shows where it begins. The rest is reached by moving it, and one press on "Fit" still shows all of it.

## What changes

| Topic | Before | After |
|---|---|---|
| A flowchart on a phone | Opens at 29 percent, all of it, too small to read | Opens at 100 percent and shows the first boxes |
| A large diagram in a wide window | As small as it takes to show all | Never below 85 percent at first |
| A diagram that fits | Shows all of it | As before |
| "Fit", the key 0 and the double click | Show all of it | As before |

## What it looks like

![A flowchart on a phone](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| Not all of it shows at first | Who wants the whole picture presses "Fit" once. |
| The beginning comes from the text | The text says whether a diagram runs down, up, left or right. Where a drawing is wide and its first box stands far aside, the user has to move it. |
| The direction stays | A diagram that runs across is not turned on a phone. Diagrams inside documents are turned, by Rune itself. |
| Graphs of an application's data | They still open with everything in view. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on a real phone | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that show diagrams | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| The texts of a diagram can be read when it opens. | `DGM-006` |
| A view that the user chose stays. | `DGM-004`, `DGM-006` |

## The contract in prose

All rules of version 1 stay, apart from the first look. If all of a drawing can be shown at 85 percent or more, or at 100 percent
in a pane as narrow as a phone, it is shown. Otherwise the view opens at that scale, at the edge from which the drawing runs: the
top for most, the left for a flowchart that runs across. As long as the user does nothing, this first look follows the size of the
window. As soon as the user zooms or moves, the view is the user's own. A fit shows all of the drawing, however small it gets. A new
text whose drawing has the same size keeps the view; any other starts with a first look.
