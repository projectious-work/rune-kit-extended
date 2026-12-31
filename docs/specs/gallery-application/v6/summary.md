# The gallery shows every component up to version 1.0

## In short

The gallery is the application for trying out the components. It gets a page for every feature on the way to version 1.0, smaller
groups with a sign for each page in the navigation, and a frame of its own on a phone.

## Key figures

| Figure | What it says |
|---|---|
| 36 | new pages |
| 8 | groups of own pages, instead of 6 |
| 360 | points of width at which every page can be used |

## What changes

| Topic | Before | After |
|---|---|---|
| Components shown | Those of version 0.2.0 | Every feature up to version 1.0 |
| Longest group in the navigation | 21 pages, if nothing had changed | 15 pages |
| Sign of a page of charts | The same for every page | A drawing of what the page shows |
| On a phone | The page of the computer, squeezed | Places at the bottom, one column, buttons for fingers |

## What it looks like

![Docking: panels in tabs, beside each other and floating](design/docking.png)

![Comparisons: bars, a donut and a slope chart](design/compare.png)

![A page on a phone](design/phone.png)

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

The gallery runs in a browser and as an application on the Mac. It shows the components as an application uses them, with made-up data.

Every page but the start page begins with title, sentence and the buttons to the next page, at the same place. Pages with a table, a
plan or a drawing fill the window: controls above, settings at the right. Every other page is a list of examples that also open alone.

The navigation lists the pages in groups, each page with a sign of its own, and has a search. On a phone the places stand at the
bottom, and the list of the pages is a page itself.

Everything that the gallery could do before, it can still do. Addresses of existing pages stay.
