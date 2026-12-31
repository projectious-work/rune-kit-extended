# Tables, dashboards and toolbars for narrow windows

## In short

A table turns into cards, a dashboard into a stack and a toolbar into a short line with a menu when there is little width. The
application turns this on with one call each.

## What changes

| Topic | Before | After |
|---|---|---|
| A table on a phone | Scrolls sideways | One card for each row, with all values below each other |
| A dashboard on a phone | Panels too narrow to use | Panels below each other, each to fold |
| A toolbar without room | Wraps or is cut off | One line; the rest stands in a menu |

## What it looks like

![A table as cards](design/cards.png)

![A dashboard as a stack](design/stack.png)

![A toolbar with a menu](design/toolbar.png)

## What you decide

| Point | What it means |
|---|---|
| The application has to turn it on | Nothing changes for applications of today. |
| The width of the component counts | A table in a narrow panel on a large display can show cards too. |
| Cards have no blocks of cells | Copying a block and filling need the table. |

## Promises

| Promise | Kept by |
|---|---|
| Turning the phone loses nothing: selection, order and folded groups stay. | `NAR-002` |
| The arrangement of a dashboard comes back when there is room. | `NAR-011` |
| No tool disappears; each is in the line or in the menu. | `NAR-020` |

## The contract in prose

A card has the first column as its title and the other shown columns below. It is selected and edited like a row. The order is chosen
above the cards. Groups, rows below rows, boxes and details work as in the table. In a dashboard the panels stand below each other in
the order of the layout and fold to their titles; a panel can still fill the dashboard. In a toolbar the application gives each tool a
rank; what has the lowest rank goes into the menu first.
