# The gallery shows everything in one place and in three looks

## In short

The gallery is the application for trying out the components. It now also shows the standard components of Rune, and the look of
projectious.work can be chosen in the title bar. Everything that this library adds to Rune carries the mark "Extended" and a
sentence that says what is added.

## Key figures

| Figure | What it says |
|---|---|
| 38 | new pages with standard components of Rune, all that the kitchen sink of the theme shows |
| 214 | examples on these pages |
| 21 | pages with the mark "Extended" |
| 3 | looks to choose from: neutral, projectious.work, projectious.work Deep |

## What changes

| Topic | Before | After |
|---|---|---|
| Components shown | Only those of this library | Those first, Rune's standard components below |
| Origin of a component | Not visible | The mark "Extended" in the navigation, on the start page and on the page itself |
| Look | Neutral | Neutral or one of two looks of projectious.work, each with light and dark |
| Group "Components" | This name | "Forms and patterns" |

## What it looks like

![Start page with the mark Extended and the choice of looks](design/start.png)

![A page of this library says what it adds to Rune](design/marked.png)

![Buttons of Rune in the dark look](design/buttons.png)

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
| The mark | It stands for whole pages. Buttons and fields inside of them are Rune's own. |
| Copied examples | The examples of Rune and of the theme's kitchen sink are copied and have to be renewed with each new version of Rune. |

## Promises

| Promise | Kept by |
|---|---|
| Choosing another look keeps the state of the page. | `GAL-066` |
| Rune's examples react as in the gallery they come from. | `GAL-067` |
| Every page of this library is marked and says what it adds; no other page is. | `GAL-072`, `GAL-073` |
| Every table shows its rows, and nothing is cut off. | `GAL-065`, `GAL-070` |
| The standard examples load nothing from the internet and open no link. | `GAL-071` |

## The contract in prose

The gallery runs in a browser and as an application on the Mac. In the title bar stand the size, the look and the appearance: light,
dark or like the system. It starts with the neutral look. Another choice changes colors, fonts and distances of all visible
parts at once, while a zoom or a selected row stays.

The navigation has two parts. The first holds the components of this library, from workbenches to plans. The second holds 38 pages
with Rune's standard components, such as buttons, fields, menus, tables and text. Their examples come from Rune's own gallery or,
where it has none, from the kitchen sink of the theme, and react in the same way. Pages of both parts are found by the search, open by address, and show each example alone if wanted.

Pages of the first part carry the mark "Extended": in the navigation, on their tile and under their title, there with a sentence that
says what they add to Rune. The start page explains the mark. It is a word and not only a color, so everybody can read it.

In each look, edges of controls and quiet text have to reach a minimum contrast. Tests draw every page in each look and appearance
and check that tables show their rows and that nothing is cut off.

Recordings, the build scripts and the pages that existed before work as they did.
