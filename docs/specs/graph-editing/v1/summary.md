# Change hierarchies, networks and systems by dragging

## In short

Users change what a tree diagram, a network and a drawing of systems show: they drag parts, link, rename, add and
delete them, and take back any step. Everything also works with buttons and with the keyboard.

## What changes

| Topic | Before | After |
|---|---|---|
| Hierarchy | Can be opened and closed | Entries can also go below or beside another one |
| Network | Arranged by the library only | Nodes can be moved and linked by hand |
| Systems | Come from the application only | Users change groups and connections; states still come from the application |
| Mistakes | Not applicable | 200 steps can be taken back |

## What it looks like

![Eva is dragged to Dan](design/drag.png)

![How a change is made](diagrams/flow.toml)

## What you decide

| Point | What it means |
|---|---|
| Editing is off at first | The application switches it on and decides on each change. |
| Cards and boxes have no free places | Only the nodes of a network stay where somebody drops them. |
| A finger moves only what is selected | Elsewhere it moves the picture. |
| Limit | Names have at most 500 letters. |

## Terms and idea explained

- **Step:** one change that can be taken back, for example one drag.
- **Handle:** the round sign with an arrow beside a selected node, from which a link is drawn.

Example: Uma moves Eva to the team of Dan. Dan's card gets a frame and says "Below Dan" before she lets go. It was the
wrong Eva, so she takes the step back.

## Status

| Step | State | Deviation |
|---|---|---|
| Components and their tests | done | None |
| Pages in the gallery | done | None |
| Trial on the Mac, on a phone and with a screen reader | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want editing | Keep the history, answer each proposal, show the history again and save it. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Every change can be taken back. | `GRE-010`, `GRE-012` |
| Nothing needs dragging. | `GRE-024` |
| A refused change leaves nothing behind. | `GRE-011`, `GRE-021` |
| The picture does not jump after a change. | `GRE-026` |

## The contract in prose

The application keeps the hierarchy, the network or the topology in a history and shows it. It says what happens with
each change; without that the view only shows.

The user drags a part. The place where it would land is marked and named, and a drop there proposes one change. A line
of buttons and keys offer the same: adding, renaming, linking, moving to a target from a list, and deleting. The
application makes the change or not, and shows its history again. Undo and redo are proposals too.

A new report about systems changes their states and leaves alone what the user did.
