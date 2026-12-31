# Writing a plan in the Gantt chart

## In short

Planners can now write a whole plan in the chart: they create tasks, name them, delete them and put them into order, by keys, buttons
or by dragging a row. As before, the chart only proposes, and the application decides.

## What changes

| Topic | Before | After |
|---|---|---|
| New tasks | Only from the application | A key or a button; the title is written in the row |
| Titles | Fixed | Double-click or F2 |
| Deleting | Not available | With all parts and dependencies, and it can be taken back |
| Order and phases | Fixed | Drag the row, or use the keys |

## What it looks like

![A row is being moved in the plan](design/arrange.png)

![A new task gets its title](design/title.png)

## What you decide

| Point | What it means |
|---|---|
| Off by default | An application switches this on when it can store new, renamed, deleted and arranged tasks. |
| No question before deleting | Deleting is proposed at once and can be taken back; the application can lock tasks. |
| Delete means the task | Where this is on, the Delete key deletes the task. A dependency is deleted with U. |
| Applications must know four new changes | One that lists every kind of change has to add them, or it no longer compiles. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that match on every kind of change | Add the four new ones. As long as the switch is off, they never arrive. |
| Applications that want it | Switch it on, store the changes and give new tasks an identity of their own where several people work. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Each action gives one proposal, and the chart changes nothing itself. | `GED-023` |
| A deleted task comes back with all that belonged to it. | `GED-072` |
| Nobody has to drag. | `GED-076`, `GED-078`, `GED-079`, `GED-080` |
| A locked task keeps its title and its place. | `GED-083` |

## The contract in prose

The application switches the new actions on beside editing. A new task then stands right below the current one, begins when that one
ends and lasts one column of the shown scale. Its title is written in its row. Enter proposes it; Escape or an empty title
creates nothing. Until the application answers, the row is marked as waiting. If it refuses, the row goes and the reason is shown.

A title changes in the same way. A press elsewhere keeps what was written.

Deleting takes the parts of a task and the dependencies and assignments of all of them along. The proposal lists them, so that
the application can take the deletion back. The next task becomes the current one.

A row is moved by dragging it between two others or onto one, of which it then becomes a part. A line or an edge shows the place.
Keys and buttons move it by one step. On a phone a finger scrolls the rows and moves only the chosen one.

While tasks are shown by groups, for example by person, none can be created or moved, and the chart says why. Everything else about
dates, progress, links, pauses and deadlines stays as it was.

Locks are a help and no protection: the application checks each proposal itself. Nothing is stored.
