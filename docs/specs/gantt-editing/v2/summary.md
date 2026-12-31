# Changing the details of a plan in the Gantt chart

## In short

Planners can now also split a task, join its parts again, and set its deadline and an agreed date, by keys or buttons. As before,
the chart only proposes, and the application decides.

## What changes

| Topic | Before | After |
|---|---|---|
| Interrupting work | A second task was needed | Split the task and set the length of the pause |
| Deadline and agreed date | Not available | Set, moved and cleared in the chart |
| Moving a task that has pauses | Not available | The pauses move with it |
| Consequences | Dependencies that would be contradicted | Also the deadlines and dates that would not be kept |

## What it looks like

![A task is being split](design/split.png)

## What you decide

| Point | What it means |
|---|---|
| Off by default | An application switches the four new actions on when it can store them. |
| Only facts, no block | A change that breaks a deadline is still proposed; the application may refuse it. |
| No dragging for the new actions | They use keys and buttons, which also work by touch. |
| Applications must know three new changes | One that lists every kind of change has to add them, or it no longer compiles. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that match on every kind of change | Add the three new ones. As long as the new actions are off, they never arrive. |
| Applications that want the new actions | Switch them on and store pauses, deadline and agreed date. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Each action gives one proposal, and the chart changes nothing itself. | `GED-023` |
| Every change can be taken back. | `GED-002`, `GED-050` |
| Splitting a task keeps the amount of work. | `GED-051` |
| Nobody has to drag. | `GED-020`, `GED-052`, `GED-053` |

## The contract in prose

Editing is off until the application switches it on, and it can lock single tasks. A user moves a task, changes its start, end or
progress, and links tasks, by dragging, keys or buttons. A preview shows the new values. Applying reports one proposal; Escape reports
nothing. Until the application answers, the task is marked as waiting. A refusal shows the reason.

With the details switched on, there are four more actions. Splitting starts in the middle of the work with a pause of one day, or one
hour for a task with times. The place and the length can be changed; the end moves back by the pause. Joining takes one pause
out, and the end moves forward again. A deadline starts at the last day of the task and an agreed date at its first day; both can be
moved and cleared.

A moved task keeps its pauses at the same distance. If only one end moves, the pauses stay where they are, and some work always
remains before the first and behind the last.

The preview and the proposal name the deadlines and dates that the change would break. No other task moves. A heading of a group, a
task without dates, one that is too short to split and one without a pause say why the action is not possible.

Locks are a help and no protection: the application checks each proposal itself. Nothing is stored.
