# Graphs that can be changed in the drawing

## In short

A graph of nodes and links could only be looked at. Now the user can move its nodes, link them, name them, add and delete them, if
the application allows it. Each change is one step that can be undone.

## What changes

| Topic | Before | After |
|---|---|---|
| Nodes | Stand where the application puts them | Can be dragged, added, renamed and deleted |
| Links | Only shown | Can be drawn, named and deleted |
| A press on the selected node | Opens it | The same without editing; with editing Enter opens it |
| Diagrams from a text | Drawn from the text | As before |

## What it looks like

![A node is moved](design/edit.png)

## What you decide

| Point | What it means |
|---|---|
| Editing is off at first | The application switches it on, and accepts or refuses each change. |
| Rows and columns catch a node | A node dropped a little beside the row of another one goes into it, so that lines stay straight. |
| No new kinds of nodes | Nodes with connection points and kinds belong to the node editor. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, in a browser and on a phone | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that show graphs | Nothing. Who wants editing keeps a history and answers the proposals. |

## Promises

| Promise | Kept by |
|---|---|
| Without editing the graph works as before. | `DGM-030` |
| Every change can be made with the keyboard and taken back. | `DGM-030`, `DGM-035` |
| What the application refuses changes nothing. | `DGM-030`, `DGM-038` |

## The contract in prose

All rules of version 2 stay. Where the application asks for editing, the user drags a node, and its lines follow. Near the row or
column of another node it stops there. A round handle beside the selected node draws a link to another one; a list does the same.
A double press or F2 names a node with its second line, or a link. A new node is linked from the selected one and stands at a free
place beside it. Deleting a node takes its links along, and one undo brings all of it back.

The view proposes each change, and the application makes it or refuses it. The library keeps the history and checks each change as a
whole: names, places and numbers have limits, and what does not fit changes nothing.
