# The checks learn the new areas of the library

## In short

A command checks before each change that the library keeps its own rules. The library gets thirteen new optional parts and a few separate
packages. The checks have to know them.

## What changes

| Topic | Before | After |
|---|---|---|
| Optional parts | 16 | 29, read from the building plan |
| Separate packages | None | Allowed in one folder, with the same strict rules |

## What it looks like

It is a command for developers: it prints one line for each check and has no screen.

```text
ok module-layout
ok feature-matrix
check: 17 passed, 0 failed, 0 skipped
```

## What you decide

| Point | What it means |
|---|---|
| A longer check | Each optional part is compiled alone. With 29 parts this takes longer than with 16. |

## Promises

| Promise | Kept by |
|---|---|
| No part brings something that belongs to another. | `WSC-004`, `WSC-018` |
| The separate packages follow the same rules. | `WSC-029` |

## The contract in prose

The checks read the parts of the library from its building plan. They now read the next version of it. New is a folder for separate packages,
such as scenes, simulation and connections to data sources. The library depends on none of them. They use the same version of Rune and
may not contain unsafe code; only connections to data sources may open files or network connections.
