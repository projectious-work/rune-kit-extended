# See systems and what does not work

## In short

Operators see their systems as a drawing: groups as boxes, systems as cards, connections as lines, each with its
state. What does not work stands out and is listed first. Where the application allows it, users can also change groups and connections.

## What changes

| Topic | Before | After |
|---|---|---|
| Changing groups and connections | Only in the application | Also in the drawing, where the application allows it |
| Everything else | As in version 1 | As before |

## What it looks like

![The systems of a shop while its database fails](design/page.png)

![How a new report reaches the screen](diagrams/flow.toml)

## What you decide

| Point | What it means |
|---|---|
| Four states | Working, unknown, warning and failed. Unknown counts as a problem. |
| The library asks nothing | The application collects the states and hands them over. |
| Limits | 2,000 systems, 500 groups and 5,000 connections. |

## Terms and idea explained

- **Topology:** which systems there are and how they are connected.
- **Group:** systems that belong together, for example those of one site. A group can be part of another one.

Example: The database of a shop is full. Dan opens the view, sees "Orders, Disk is full" first and, one line back, the
application that has become slow because of it.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications for operators | Collect the states, give a new report whenever they change, and decide what opening a system does. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Color is never the only sign of a state. | `TPV-020` |
| A new report never moves the picture. | `TPV-025` |
| A closed group hides no problem. | `TPV-022` |
| Everything works with the keyboard. | `TPV-023` |

## The contract in prose

The application hands over groups, systems and connections, each system and connection with its state. The library
arranges them so that connections mostly lead from left to right, and draws groups as boxes around their systems.

A group takes the worst state of what is in it. When it is closed, it shows how many systems have which problem, and
connections lead to its edge.

A list below names all problems, or what is connected with the selected system. A press or Enter on it goes to the
place. A new report changes states and nothing else. Where editing is on, users change groups, names and
connections, and the states still come from the application.
