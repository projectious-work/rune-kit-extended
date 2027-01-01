# A planning page in which everything can be edited

## In short

The example page "Project" shows a plan, the work of its people and the properties of a task side by side. Everything in it can now be
changed, in every panel, with one common way back.

## What changes

| Topic | Before | After |
|---|---|---|
| Tasks in the plan | Move and link | Also create, rename, arrange and delete |
| Work of the people | For reading | Move it, give it to someone else, change its amount |
| Going back | Undo and redo | Also back to the start with one button |

## What it looks like

![The workbench Project](design/project.png)

## What you decide

| Point | What it means |
|---|---|
| One history for all panels | Undo takes back the last change, wherever it was made. |
| Resetting can be undone | Nothing is lost by a wrong press. |

## Status

| Step | State | Deviation |
|---|---|---|
| Page and its tests | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| All panels show the same plan. | `WBX-005`, `WBX-024` |
| Every change can be taken back. | `WBX-021` |
| A value that makes no sense changes nothing. | `WBX-022` |

## The contract in prose

The gallery has four workbenches: customers, analytics, project and report. Each is one file that developers can copy, with made-up data.
In analytics, charts and a table share one filter. In the report, two numbers change a whole document.

In the project, a task that is chosen in one panel is chosen in all. The plan creates, renames, arranges and deletes tasks. The panel of
the people moves work, gives it to others and changes its amount. The properties take typed values and refuse what they cannot
read, with a reason. After every change the page says who has too much work. All changes go into one history, and one button brings
back the start. Nothing is stored or sent.
