# LaTeX gets a package of its own

## In short

This is the building plan of the library. The library can now set LaTeX documents itself. The engine that does this is large and needs
nothing of the screen, so it gets a package of its own. An application loads it only if it wants it. Nothing else changes.

## What changes

| Topic | Before | After |
|---|---|---|
| LaTeX documents | The application needed a LaTeX program beside it | The package `rune-kit-extended-tex` sets them, and the library shows the pages |
| Applications that do not want it | Nothing to load | Nothing to load: the feature `latex-engine` is off |
| All other parts | As planned in version 9 | The same |

## What it looks like

![The theme and the TeX engine are packages of their own](diagrams/container.toml)

## What you decide

| Point | What it means |
|---|---|
| A package of its own | The alternative, one more module in the library, would make each test of the engine wait for the whole library. |

## Promises

| Promise | Kept by |
|---|---|
| Nobody gets a part that is not turned on. | `RKA-007`, `RKA-008`, `RKA-106` |
| No area uses another one in a circle. | `RKA-005` |

## The contract in prose

The library has one place for each area. Whatever computes stands apart from whatever draws, so that it can be tested in seconds. Each
area may use only what the plan names.

With this version the TeX engine stands beside the library as a package. It knows neither the library nor Rune: it takes a text and gives
pages as plain data. One module of the library gets these pages ready, and one more shows them. Both exist only if an application turns
the feature on. The rules for safety that hold for the library hold for the engine too: it opens no connection, reads no file by itself
and contains no unsafe code.
