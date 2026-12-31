# Change many rows at once, after a look at what will change

## In short

Users tick rows, choose an action and first see what it will change. Only then does the application carry it out.

## What changes

| Topic | Before | After |
|---|---|---|
| Select several rows | With Ctrl or Shift held | Also with boxes, by a finger or a plain press |
| Change several rows | Built by each application | A bar with actions and a preview |

## What it looks like

![The preview of an action](design/bulk.png)

## What you decide

| Point | What it means |
|---|---|
| Every action shows a preview | There is no way around it, also for harmless ones. |
| The application says what will happen | The table cannot know it. |
| Outdated previews are refused | If the data changed meanwhile, the user looks again. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that offer actions | Give a function that says what an action would do, and one that does it. |

## Promises

| Promise | Kept by |
|---|---|
| Nothing changes without a preview. | `BKA-020` |
| What the user agreed to is still true at that moment. | `BKA-021` |

## The contract in prose

A box stands in front of each row. The bar above the table says how many are ticked and offers the actions of the
application.

An action opens a preview: how many rows change, which stay and why, and the first changes one by one. The user agrees
or cancels.
