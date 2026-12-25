# The gallery shows everything in one place and in three looks

## In short

The gallery is the application for trying out the components. It now also shows the standard components of Rune, and the look of
projectious.work can be chosen in the title bar. So own and standard components can be compared side by side.

## Key figures

| Figure | What it says |
|---|---|
| 29 | new pages with standard components of Rune |
| 191 | examples on these pages |
| 3 | looks to choose from: neutral, projectious.work, projectious.work Deep |

## What changes

| Topic | Before | After |
|---|---|---|
| Components shown | Only those of this library | Those first, Rune's standard components below |
| Look | Neutral | Neutral or one of two looks of projectious.work, each with light and dark |
| Group "Components" | This name | "Forms and patterns" |

## What it looks like

![Start page with the choice of looks](design/start.png)

![Buttons of Rune in the dark look](design/buttons.png)

![Charts in the darkest look](design/charts.png)

## Options with pros and cons

### Extend the gallery (recommended)

The existing application gets the pages and the choice.

- For: one place for everything.
- For: navigation, search and start page exist already.
- Against: the navigation becomes longer.
- Effort: medium

### A second application

A kitchen sink of its own beside the gallery.

- For: the gallery stays small.
- Against: navigation, search and start page have to be built and cared for twice.
- Effort: high

## What you decide

| Point | What it means |
|---|---|
| One application | The gallery is extended; no second kitchen sink is built. |
| Order | Own components stand first, Rune's below. |
| Copied examples | The examples of Rune are copied and have to be renewed with each new version of Rune. |

## Promises

| Promise | Kept by |
|---|---|
| Choosing another look keeps the state of the page. | `GAL-066` |
| Rune's examples react as in Rune's own gallery. | `GAL-067` |
| Every table shows its rows, and nothing is cut off. | `GAL-065`, `GAL-070` |
| The standard examples load nothing from the internet and open no link. | `GAL-071` |

## The contract in prose

The gallery runs in a browser and as an application on the Mac. In the title bar stand the size, the look and the appearance: light,
dark or like the system. It starts with the neutral look. Another choice changes colors, fonts and distances of all visible
parts at once, while a zoom or a selected row stays.

The navigation has two parts. The first holds the components of this library, from workbenches to plans. The second holds 29 pages
with Rune's standard components, such as buttons, fields, menus, tables and text. Their examples come from Rune's own gallery and
react in the same way. Pages of both parts are found by the search, open by address, and show each example alone if wanted.

In each look, edges of controls and quiet text have to reach a minimum contrast. Tests draw every page in each look and appearance
and check that tables show their rows and that nothing is cut off.

Recordings, the build scripts and the pages that existed before work as they did.
