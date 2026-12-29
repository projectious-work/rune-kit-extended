# Places for the new areas of the library

## In short

This is the building plan of the library. It gets places for maps, schedules, editors, files, an assistant and operations, and rules for
fingers and narrow windows. What exists keeps its place.

## What changes

| Topic | Before | After |
|---|---|---|
| Optional parts | 16 | 29, each can be turned on alone |
| Touch | No rule | One place recognizes gestures; every component adapts to the width it gets |
| Languages | English | English and German |
| Data sources | Only through the application | Also through small separate packages, for example for SQLite |

## What it looks like

![Existing and new areas share the design tokens and one drawing module](diagrams/component.toml)

## What you decide

| Point | What it means |
|---|---|
| Still one library | The new areas are switches of the same library. A full build takes longer; an application that turns on one part does not notice it. |
| Separate packages for data sources | The library itself keeps no access to network and files. |

## Promises

| Promise | Kept by |
|---|---|
| Nobody gets a part that is not turned on. | `RKA-007`, `RKA-008` |
| Finger and mouse do the same. | `RKA-098` |
| An adapter keeps no passwords. | `RKA-101` |

## The contract in prose

The library has one place for each area. Whatever computes stands apart from whatever draws, so that it can be tested in seconds. The new
areas follow this rule. They use the same design values and the same drawing as the existing ones and do not know each other, so
several can be built at the same time.

Components adapt to the space that they get. A table in a narrow panel behaves like one on a phone. Gestures are recognized in one
place and lead to the same result as the mouse.

Packages for data sources stand outside of the library. They get their access from the application and store none of it.
