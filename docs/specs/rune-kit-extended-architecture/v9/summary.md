# Other programs can send commands to an application

## In short

This is the building plan of the library. It gets a place for commands that scripts and agents on the same device may send, and a small
package that lets them in. Nothing changes for an application that does not want this.

## What changes

| Topic | Before | After |
|---|---|---|
| Commands from other programs | No place in the plan | A part for the rules and one for the switch that the user sees |
| The door for programs | None | A package of its own; the library still opens no connection |
| All other parts | As planned in version 8 | The same |

## What it looks like

![Existing and new areas share the design tokens and one drawing module](diagrams/component.toml)

## What you decide

| Point | What it means |
|---|---|
| A package of its own for the door | The alternative, a door inside the library, would give every application code that opens connections. |

## Promises

| Promise | Kept by |
|---|---|
| Nobody gets a part that is not turned on. | `RKA-007`, `RKA-008` |
| No area uses another one in a circle. | `RKA-005` |

## The contract in prose

The library has one place for each area. Whatever computes stands apart from whatever draws, so that it can be tested in seconds. Each
area may use only what the plan names. The base holds small types that all areas share, and is always part of the library.

With this version the rules for commands stand in the library, where they can be tested without a window. The package only carries lines
between the programs and the application.
