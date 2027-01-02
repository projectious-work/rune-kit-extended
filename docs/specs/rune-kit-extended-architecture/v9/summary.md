# Notations may use the shared base of the library

## In short

This is the building plan of the library. Chess, chemistry, formulas and references may now use the small base that all other areas use
already. This lets every notation speak the same language with the editor beside it. Nothing else changes.

## What changes

| Topic | Before | After |
|---|---|---|
| Chess, chemistry, formulas, references | Stood alone | Use the shared base, such as the type for a suggestion |
| Algorithms and references | Did not know formulas | Use formulas where an application has them turned on |
| All other parts | As planned in version 7 | The same |

## What it looks like

![Existing and new areas share the design tokens and one drawing module](diagrams/component.toml)

## What you decide

| Point | What it means |
|---|---|
| One base for all notations | The alternative, a copy of the same types in each area, would need a translation in every application. |

## Promises

| Promise | Kept by |
|---|---|
| Nobody gets a part that is not turned on. | `RKA-007`, `RKA-008` |
| No area uses another one in a circle. | `RKA-005` |

## The contract in prose

The library has one place for each area. Whatever computes stands apart from whatever draws, so that it can be tested in seconds. Each
area may use only what the plan names. The base holds small types that all areas share, and is always part of the library.

With this version the notations use the base for their suggestions, examples and mistakes. An application passes them to the editor as they
are.
