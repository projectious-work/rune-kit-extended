# Every part has a switch of its own

## In short

This is the building plan of the library. Until now an application could turn on whole areas only, such as all charts or all
drawings. Now it turns on each component, chart and drawing one by one, and everything else stays out. The switches for whole areas
stay and mean the same.

## What changes

| Topic | Before | After |
|---|---|---|
| One Kanban board | Needed all forms and inputs | Needs the board |
| One kind of drawing | Needed all drawings, the graph editor and Mermaid diagrams | Needs this kind of drawing |
| A whole area | One switch | The same switch, which turns on all its parts |
| Everything | A list of 38 switches | One switch, `full` |

## What it looks like

![Each area is made of parts that an application turns on one by one](diagrams/component.toml)

## What you decide

| Point | What it means |
|---|---|
| A switch for each part | About 140 names to keep stable. In return an application compiles only what it shows. |
| The old switches stay | No application has to change anything. |

## Promises

| Promise | Kept by |
|---|---|
| Nobody gets a part that is not turned on. | `RKA-007`, `RKA-008` |
| Each part works alone, and with export, formulas and storage. | `RKA-007`, `RKA-104` |
| A new part gets its own switch. | `RKA-103` |
| No area uses another one in a circle. | `RKA-005` |

## The contract in prose

The library has one place for each area, and each area is made of parts. A part is what an application shows: a component, a kind of
chart, a kind of drawing. Each part has a switch and brings what it needs by itself. What the parts of an area share has a switch too, but
only for the library; its name ends in `-base`.

The checks of the project compile the library once with each switch alone, so that no part quietly needs another one.
