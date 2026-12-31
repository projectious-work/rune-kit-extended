# Moving tasks on the roadmap and in the calendar

## In short

Planners can now move tasks on the roadmap and in the calendar, by dragging, keys or buttons. As in the Gantt chart, the view only
proposes, and the application decides.

## What changes

| Topic | Before | After |
|---|---|---|
| Dates on the roadmap | For reading | Drag a task or one of its ends |
| Phases on the roadmap | For reading | Drag a task into another lane |
| Dates in the calendar | For reading | Drag a task to another day, or one of its ends |

## What it looks like

![A task is being moved on the roadmap](design/roadmap.png)

![A task is being moved in the calendar](design/calendar.png)

## What you decide

| Point | What it means |
|---|---|
| Off by default | An application switches moving on, and other lanes separately. |
| Another lane keeps the days | One drag changes either the days or the phase, never both. |
| Lanes that the application made | They stay as they are; only days change there. |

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
| Applications that want it | Switch it on and answer the proposals, as for the Gantt chart. |
| Applications that compare events by `Eq` | Use `PartialEq`. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Each action gives one proposal, and the view changes nothing itself. | `PLV-071`, `PLV-050` |
| Nobody has to drag. | `PLV-063`, `PLV-069` |
| A finger that scrolls moves no task by mistake. | `PLV-070` |

## The contract in prose

The resource view, the calendar and the roadmap show the plan of the application. Where it switches moving on, a user drags a task
to other days. The old place becomes pale, a dashed box shows the new one, and a line says the new days and which deadline they
would miss. Letting go proposes the change. Escape proposes nothing.

A drag of the start or end changes only that one. In the calendar this is possible where the task really begins or ends, not where a
week cuts it. On the roadmap a task can also go into another lane; it becomes a part of that phase and keeps its days.

The same works with keys and with buttons, in steps of a day in the calendar and of a day, a week or four weeks on the roadmap. On a
phone a finger scrolls, and only the chosen task can be moved.

Until the application answers, the task is marked as waiting. A refusal shows the reason. Phases, locked tasks and tasks without
dates do not move, and the view says why. Nothing is stored, and locks are no protection: the application checks each proposal.
