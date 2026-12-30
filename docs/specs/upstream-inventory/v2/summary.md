# The list of capabilities covers the new areas

## In short

A table in the documentation says for each promised capability whether it is there, and where its code, example and tests are. A check
compares it with the plan of the product. It now reads the newest plan.

## What changes

| Topic | Before | After |
|---|---|---|
| Areas in the table | 9 | 15 |
| Capabilities in the table | 40 | 60 |

## What it looks like

It is a table of the documentation and has no screen. The check prints one line.

```text
ok capability-matrix-paths
```

## What you decide

| Point | What it means |
|---|---|
| Newest plan | The table must cover all fifteen areas. Areas without a line stop the check. |

## Promises

| Promise | Kept by |
|---|---|
| Each capability of the plan has one line in the table | `UPI-022` |
| Every named file exists | `UPI-026` |
| What is called available has an example and tests | `UPI-027` |

## The contract in prose

The library promises capabilities in its plan, such as a chart with a zoom or a calendar by the hour. The table lists each of them, says
whether it is complete or partial, and names the files with its code, its example and its tests. When the plan grows, the check fails
until the table has a line for each new capability. When a file is moved, the check fails until the table names the new place. This version
changes only which edition of the plan is read.
