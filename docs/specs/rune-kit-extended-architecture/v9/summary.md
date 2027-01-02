# The new parts of version 1.1.0 get their place

## In short

This is the building plan of the library. It gets a place for marks on every view, an editor for LaTeX, commands from other programs, a
mailbox, conversations, a designer for forms and an editor for rules. Nothing changes for an application that turns none of them on.

## What changes

| Topic | Before | After |
|---|---|---|
| Marks, LaTeX, commands, mailbox, conversations, rules | No place in the plan | For each, a part that computes and one that draws |
| Conditions in forms, a designer for forms | Conditions only together with tables | A part for each |
| Commands from scripts and agents | No way in | A separate package opens the door; the library opens no connection |
| Sound and gamepads for games | None | A separate package |
| All other parts | As planned in version 8 | The same |

## What it looks like

![Existing and new areas share the design tokens and one drawing module](diagrams/component.toml)

## What you decide

| Point | What it means |
|---|---|
| Separate packages for commands and for sound | Inside the library, every application would get code that opens connections or runs a thread. |

## Promises

| Promise | Kept by |
|---|---|
| Nobody gets a part that is not turned on. | `RKA-007`, `RKA-008` |
| No area uses another one in a circle. | `RKA-005` |
| Only one package reaches sound and gamepads. | `RKA-105` |

## The contract in prose

The library has one place for each area. Whatever computes stands apart from whatever draws, so that it can be tested in seconds. Each
area may use only what the plan names.

With this version the rules for messages, commands, marks and conditions stand in the library, where they can be tested without a window. The
network, the files and the programs behind them stay with the application or with a package of their own.
