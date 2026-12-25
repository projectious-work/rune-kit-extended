# One optional module connects the library with the theme

## In short

This is the building plan of the library. New is one optional part that reads the values of the projectious.work theme and hands
them to the tables, charts and plans. The plan also says where examples stand that are taken from Rune.

## What changes

| Topic | Before | After |
|---|---|---|
| Theme packages | Forbidden for this library | One is allowed, only if a developer turns it on |
| Parts of the library | No part for a brand | One optional part, which no other part uses |
| Examples from Rune | No rule | Own folder with license, origin and list of changes |

## What it looks like

![The new part reads the theme and fills the values that all components read](diagrams/component.toml)

## What you decide

| Point | What it means |
|---|---|
| Direction | The library may use the theme's package, never the reverse. |
| Copied examples | About 7,800 lines from Rune, under the MIT license, come into the repository, not into the library. |

## Promises

| Promise | Kept by |
|---|---|
| Only the new option brings the theme into a program. | `RKA-074`, `RKA-094` |
| Library and theme never need each other in a circle. | `RKA-095` |
| Copied code is marked and stays out of the library. | `RKA-096` |

## The contract in prose

The library is one package with two layers: calculations that need no window, and components that draw with Rune. Each area is a
feature that a developer turns on. Local checks enforce which part may use which.

This version adds one part, reached through the feature `theme-projectious`. It reads the values of the separate theme package and
assigns them to the groups of design values from which every component already takes its colors, distances and text sizes. No
other part uses it or names the theme, and it holds no value of its own. Without the feature the theme's package is not part of
the program.

The library names an exact version of the theme. That version must not depend on the library, and it must use the same revision of
Rune. When Rune moves on, the theme changes first. Checks refuse a version that breaks these rules.

The gallery takes examples from Rune's own gallery and from the kitchen sink of the theme. They stand in one folder with the licenses, the revisions they come from and a
list of the changes. The library itself contains none of them.
