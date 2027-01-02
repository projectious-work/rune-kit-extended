# The checks accept parts that are still to come

## In short

A command checks before each change that the library keeps its own rules. The building plan now names several parts that arrive one after the
other. The checks wait with a part until its first file is there.

## What changes

| Topic | Before | After |
|---|---|---|
| A planned part that shares something with an existing one | Reported as missing | Accepted until it is started |
| A part that is started | All rules hold | The same |

## What it looks like

It is a command for developers: it prints one line for each check and has no screen.

```text
ok module-layout
ok feature-matrix
check: 16 passed, 0 failed, 0 skipped
```

## What you decide

| Point | What it means |
|---|---|
| One plan for all coming parts | The alternative, a new plan for each part, would change the same file many times. |

## Promises

| Promise | Kept by |
|---|---|
| A part that is started is checked as a whole. | `WSC-028` |
| No part brings something that belongs to another. | `WSC-004`, `WSC-018` |

## The contract in prose

The checks read the parts of the library from its building plan. A part that only stands in the plan is not reported. As soon as the
library names it or one of its own files exists, every rule holds for it. Modules that another part has as well do not count as a start.
