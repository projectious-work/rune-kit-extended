# Read entities, their relations and process chains

## In short

Users see the things of a system with their relations, in two usual notations, and the steps of a process as a chain. The
application gives only the data; the library finds the places.

## What changes

| Topic | Before | After |
|---|---|---|
| Tables of a database | Mermaid text | A drawing with columns, keys and crow's feet, whose parts can be selected |
| First idea of a data model | Not available | Rectangles, diamonds and ellipses after Chen |
| Steps of a process | Flow charts from Mermaid text | A line, rows or a circle with process shapes, states and branches |

## What it looks like

![The tables of a shop](design/page.png)

![How a drawing comes about](diagrams/flow.toml)

## What you decide

| Point | What it means |
|---|---|
| Places come from the library | Boxes cannot be dragged. |
| Relations with attributes | With crow's feet they are tables of their own. |
| Limits | 200 entities, 400 relations and 500 steps; more are refused. |

## Terms and idea explained

- **Entity:** a kind of thing that a system knows, such as a customer.
- **Relation:** what entities have to do with each other, such as "a customer places orders".
- **Crow's foot:** three short lines at the end of a line that mean "many".
- **Weak entity:** something that is told apart only together with another thing, such as the lines of an order.

Example: Ben sees two short lines at the customer and a circle with a crow's foot at the order. So each order has exactly one
customer, and a customer may have no order yet.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that show data models or processes | Give entities and relations, or steps and branches, and choose the notation or the course. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| No box covers another one. | `RCH-020`, `RCH-030`, `RCH-051` |
| Everything that the picture says can be read out. | `RCH-040`, `RCH-056` |
| Color is never the only sign. | `RCH-058` |
| Wrong data are refused with a reason. | `RCH-010`, `RCH-050` |

## The contract in prose

The application hands over entities with their attributes, and relations that name how many things of each entity belong
together. It chooses the notation of Chen or tables with crow's feet, and whether related things stand beside or below each
other.

A chain is a list of steps with shapes and, if wanted, states. It runs in a line, in rows or on a circle. In a line,
branches leave it at one step and may come back at a later one.

Zoom, selection, keyboard, reading out and saving as a file are those that all drawings share.
