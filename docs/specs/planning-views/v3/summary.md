# Changing who works when

## In short

Planners can now give work to someone else, move it to other days and change its amount right in the resource view, by dragging, keys
or buttons. The view only proposes, and the application decides.

## What changes

| Topic | Before | After |
|---|---|---|
| Who works on a task | For reading | Drag the work into the row of someone else, add a person or end their work |
| When the work is done | For reading | Drag it to other days or weeks |
| How much of a person it takes | For reading | Change the amount in steps |
| Too much work | Seen after the change | The view says it before anything is proposed |

## What it looks like

![Work is moved in the resource view](design/resources.png)

![A task is being moved on the roadmap](design/roadmap.png)

![A task is being moved in the calendar](design/calendar.png)

## What you decide

| Point | What it means |
|---|---|
| Off by default | An application switches changing work on for this view. |
| Another person keeps the days | One drag changes either the days or the person, never both. |
| A new person starts with their whole time | The amount can be lowered at once; the preview warns when it is too much. |
| No question before work ends | The application can take it back with one step. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Pages in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want it | Switch it on and answer the proposals. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Each action gives one proposal, and the view changes nothing itself. | `PLV-081`, `PLV-050` |
| Nobody has to drag. | `PLV-075`, `PLV-063`, `PLV-069` |
| A finger that scrolls moves no work by mistake. | `PLV-080` |

## The contract in prose

The resource view, the calendar and the roadmap show the plan of the application. On the roadmap and in the calendar users move
tasks as before.

Where the application switches it on, the resource view changes work too. A press on a cell chooses the task that fills it.
Dragging it sideways moves the task by whole days. Dragging it into another row
gives the work to that person, on the same days. While it is held, the old cells are pale, dashed boxes show the new place, and
all sums already count the change. Buttons and keys do the same, and also change the amount, add a person and end their work.

Until the application answers, the task is marked as waiting. A refusal shows the reason. Locked tasks do not change, phases and tasks
without dates can only lose work that they have, nobody gets a task twice, and the view says why. Nothing is stored, and locks are no protection: the
application checks each proposal.
