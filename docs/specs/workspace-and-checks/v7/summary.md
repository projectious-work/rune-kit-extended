# The checks accept a package for LaTeX

## In short

A command checks before each change that the library keeps its own rules. One rule was that the library uses no package of this repository.
The engine for LaTeX is such a package, so the rule now allows what the building plan names.

## What changes

| Topic | Before | After |
|---|---|---|
| A package that the building plan names for a part | Reported | Accepted |
| Any other package of this repository | Reported | The same |

## What it looks like

It is a command for developers: it prints one line for each check and has no screen.

```text
ok build-settings
check: 16 passed, 0 failed, 0 skipped
```

## What you decide

| Point | What it means |
|---|---|
| The plan decides | A new exception needs a new version of the plan, which you approve. |

## Promises

| Promise | Kept by |
|---|---|
| The library gets only packages that the plan names. | `WSC-001`, `WSC-002` |

## The contract in prose

The checks compare the packages that the library uses with its building plan. What the plan names for a part may be used by that part alone.
Everything else is reported, as before.
