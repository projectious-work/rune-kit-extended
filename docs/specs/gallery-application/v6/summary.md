# The gallery shows the new components, and all pages look alike

## In short

The gallery is the application for trying out the components. It gets nine new pages, five new inputs on the page "Forms", and
the color themes in the choice of looks. All pages get the same head, the same margin and the same order of controls.

## Key figures

| Figure | What it says |
|---|---|
| 9 | new pages: agent actions, version history, board, network, capacity, pivot table, diagrams, delivery charts, shares and flows |
| 5 | new inputs on "Forms": number, tags, two lists, tree, files |
| 75 | color themes that can be chosen in addition |

## What changes

| Topic | Before | After |
|---|---|---|
| Components shown | Those of version 0.1.0 | Those of version 0.2.0 as well |
| Looks | Neutral and two of projectious.work | Also the color themes, with a search |
| Start of a page | Three different layouts | The same head on every page |
| Settings beside a table | A narrow column without headings | One column with headings |
| Tables of orders | The last column cut off | Every column visible |

## What it looks like

![The new layout: head, one row of controls, settings at the right](design/data-grid.png)

![Treemap, sunburst and Sankey diagram as examples](design/shares.png)

![Versions and their differences](design/versions.png)

The new pages are shown before they get the new layout; the version history also lacks the mark "Extended".

## What you decide

| Point | What it means |
|---|---|
| Shared plan | "Network" and "Capacity" show the plan of the page "Project", with the changes made there. |
| Color themes in the tests | Each color theme is tested with the start page, not with every page. |
| One appearance only | Where a theme is only light or only dark, the choice of the appearance is disabled. |

## Promises

| Promise | Kept by |
|---|---|
| The new pages show every new component with made-up data. | `GAL-046`, `GAL-049`, `GAL-061`, `GAL-062` |
| Title, sentence and buttons stand at the same place on every page after the start page. | `GAL-080`, `GAL-081` |
| Controls stand in one row, settings at the right. | `GAL-082` |
| The tables of orders show all columns in a window of the usual size. | `GAL-083` |
| A copy of the browser build names the licenses of all its parts. | `GAL-079` |
| Restoring an old version keeps all others. | `GAL-078` |
| The page for agent actions runs nothing; it only shows what would run. | `GAL-076` |
| Every color theme can be found and chosen, and the state of the page stays. | `GAL-074`, `GAL-066` |

## The contract in prose

The gallery runs in a browser and as an application on the Mac. It shows the components as an application uses them.

On "Board" a person moves cards; the page accepts or refuses each move and says so. "Network" and "Capacity" show the plan of the
project: which tasks delay the end, and who has too much work. "Pivot table" totals 5,000 made-up orders. "Diagrams",
"Delivery charts" and "Shares and flows" hold examples that also open alone. "Agent actions" shows how a person
checks what an agent wants to do; "States and notices" also lists what has access. "Version history"
compares versions of a document or a record and restores one. A panel of a dashboard can fill all of it for a
while. All these pages are marked "Extended".

Every page but the start page begins with title, sentence and the buttons to the next page, at the same place. Pages with a table, a plan or a board
fill the window: controls above, settings at the right. Numbers on the axes of the plot page no longer cover the data.

The list of looks also holds the color themes, sorted by family, with a search and samples of their colors. A choice changes all
visible parts at once.

Everything that the gallery could do before, it can still do.
