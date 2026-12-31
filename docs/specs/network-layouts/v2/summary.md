# Explore large networks that arrange themselves

## In short

Users explore networks of up to 10,000 nodes. The library finds the places in five ways, and a search, a list and an
overview map help to follow the links. Where the application allows it, users can also change the network in place.

## What changes

| Topic | Before | After |
|---|---|---|
| Changing the network | Only in the application | Also in the drawing, where the application allows it |
| Another arrangement | Only for a new network | Also for the network as the user left it |
| Everything else | As in version 1 | As before |

## What it looks like

![A network of 120 packages](design/page.png)

![How a network comes to the screen](diagrams/flow.toml)

## What you decide

| Point | What it means |
|---|---|
| Five fixed ways | Layers to the right or down, forces, a circle and rings. Others can be added later. |
| Editing is off at first | The application switches it on; `graph-editing@v1` describes it. |
| Limits | 10,000 nodes and 40,000 links; more are refused. |

## Terms and idea explained

- **Node and link:** a thing, and a line that says which thing leads to which other one.
- **Layers:** nodes stand in columns or rows, so that the links lead one way.
- **Forces:** linked nodes attract each other, all others keep apart; what belongs together ends up together.

Example: Ada wants to replace a library. She types its name, sees the four packages that need it and follows one of
them to the next.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that show networks | Give nodes and links, and for thousands of nodes divide the work into steps. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| No node covers another one. | `NWL-010` |
| The same data always give the same picture. | `NWL-015` |
| Every node can be reached with the keyboard. | `NWL-021` |
| Data that are too large or wrong are refused with a reason. | `NWL-014` |

## The contract in prose

The application hands over nodes with a name, and if wanted a group and a weight, and the links between them. It
chooses how the nodes are arranged. For small graphs the places are there at once; for large ones the application can
let the work run in steps and show something else meanwhile.

The user zooms, moves the picture and presses nodes. The selected node and what it is linked with stand out, and a
list names them with the direction of each link. Typing in the search field lists all nodes with that text. An
overview map appears when a part is out of view.

The view reports what is selected and what is opened. Where editing is on, it proposes changes and the application
makes them. A graph with doubled names, unknown ends or
too many nodes is refused with a reason.
