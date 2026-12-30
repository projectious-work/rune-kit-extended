# Applications can offer the look of projectious.work

## In short

An application that is built with this library can offer its users the look of projectious.work next to the neutral one. Tables,
charts and plans then take the colors, fonts and distances of the brand, just like the buttons and fields around them.

## What changes

| Topic | Before | After |
|---|---|---|
| Where the look is offered | Only through the package of the theme, which had to know this library | As a choice in this library |
| Who needs whom | The theme needs this library | This library can use the theme; the theme needs only Rune, the base for user interfaces |
| What the look covers | Colors, text and charts | Everything that this library adds to Rune's look, distances and plans included |
| Applications that do not want it | Not affected | Not affected: the choice is off until a developer turns it on |

## What it looks like

![A page with charts and a table in the light look of projectious.work](design/analytics.png)

## Options with pros and cons

### This library uses the theme (recommended)

The theme stays a package of its own. This library reads its values if a developer asks for it.

- For: the theme works for every Rune application.
- For: the look can be offered as a choice here.
- Against: a new version of Rune has to reach the theme first.
- Effort: medium

### The theme uses this library

As it was until now.

- For: nothing has to move.
- Against: the theme cannot stay free of this library, which the owner wants.
- Effort: low

### A copy of the brand's values in this library

The library holds colors and distances itself.

- For: no second package is needed.
- Against: two sources for one brand drift apart.
- Effort: low

## What you decide

| Point | What it means |
|---|---|
| Direction | This library may name one brand and use its package. Other brands stay outside. |
| Readability | Quiet text on dialogs is too weak in both dark looks (3.71 instead of 4.5 to 1), and slightly too weak on floating surfaces in Navy Dark (4.43). It is accepted for now and has to be solved in the brand. |
| Distances | The tighter spacing of the brand for tools is used: 16 inside of a card, 24 between sections. |
| Order | A new version of Rune goes into the theme first, then into this library. |

## Promises

| Promise | Kept by |
|---|---|
| An application that does not choose the look does not contain it. | `PTH-002` |
| The values of the brand stand in one place only. | `PTH-004` |
| Changing the look does not need a restart, and the application decides about it. | `PTH-011`, `PTH-015` |
| No group of design values of this library is forgotten: each is set for the brand or follows from it by a rule. | `PTH-006`, `PTH-008`, `PTH-016` |
| Weak contrast is found by a test, not by a user. | `PTH-012`, `PTH-013` |

## The contract in prose

The library gets an optional feature called `theme-projectious`. A developer who turns it on gets a function that returns the
complete set of design values for one of three looks: Light, Navy Dark and Deep Dark. This set is the theme's own, extended by
what only this library knows: the general design layer with distances, text styles, surfaces, breakpoints and motion, the
colors of charts, and weekends in plans that stay quieter than working days, and blue bars for tasks, so that red is left for critical ones. A list names every group of design values, and a test
fails if a new group is missing in it. Everything that the brand does not define follows from the theme by the same rules as in the
neutral look.

The library holds no number of the brand. It reads each from the theme's package, so a new release of the brand needs no change
here. The tests read the expected values from the theme as well.

If a user asks their system for more contrast, edges and quiet text become stronger while the colors of the chart series stay.
Tests measure the contrast in each look. Three known gaps are listed with their numbers and reasons.

The library neither remembers which look is chosen nor loads fonts by itself. Both belong to the application, and the
documentation shows how it is done, also while the application runs.
