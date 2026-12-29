# Which tasks delay the end of a plan

## In short

The library calculates from the tasks, their dependencies and the working days which tasks must not slip if the end of the plan is
to hold, and how much room the others have. The network of tasks shows the result.

## What changes

| Topic | Before | After |
|---|---|---|
| Tasks that decide the end | Found by hand | Calculated and marked |
| Room of the other tasks | Unknown | Stated in words for each task, for example in days |
| Dates that contradict a dependency | Reported only for a change that is being proposed | Listed for the whole plan |

## What it looks like

![Critical tasks in the network](design/critical-tasks.png)

## What you decide

| Point | What it means |
|---|---|
| The dates of the plan count | A task starts no earlier than its date in the plan, even if its predecessors end sooner. |
| Delays count working time | "Two days after" a Friday ends after Tuesday. The Gantt editing still counts plain days, so the two can differ. |
| Slack in words counts days of 24 hours | With eight working hours a day, three free working days read as "1 day" and four as "32 hours". Without stated hours a day is a day. |
| No date is moved | The library only calculates; it does not reschedule. |
| Not shown in the Gantt chart yet | The marks appear in the network of tasks; the Gantt chart follows in a later version. |
| New texts | An application that lists every text of the library itself has to add the new ones, or it no longer compiles. |

## Terms and idea explained

- **Critical path:** the chain of tasks that decides when the plan ends. If one of them takes a day longer, the end moves by a day.
- **Slack:** the time by which a task may slip without moving the end.

Example: a move waits for "Paint the rooms" (six days) and for "Order the van" (two days), and both can start on the same day.
Then painting is critical, and ordering the van has four days of slack.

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
| Applications that list every text of the library | Add the new texts, or use the default for the rest. Going back means removing them. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| A delay within the slack does not move the end. | `CRP-022` |
| Weekends, holidays and stated working hours are respected. | `CRP-011` |
| Contradicting dates are listed, not hidden. | `CRP-025` |
| The plan of the application is never changed. | `CRP-001` |

## The contract in prose

The application gives a plan, a time zone and rules: the working calendar, if wanted the day up to which progress is known, and
the amount of slack below which a task counts as nearly critical. The library changes none of it and does not ask for the time.

All durations, delays and slack are working time. A working day counts 24 hours, or the stated hours where the calendar has them;
tasks that are planned in days keep their days either way. The date that a task has in the plan is its earliest possible start.
Finished tasks keep their dates and are never critical. If the day of knowledge is given, unfinished work cannot lie before it.

For each task the result gives the earliest and the latest start and finish, the slack up to the end of the plan and the slack up to
the next task. Slack is never negative. A task without slack is critical. All four kinds of dependencies count, with their delays.
If the dates of the plan break a dependency, the dependency wins in the calculation, and it is listed.

A dependency on a group holds back all tasks in it, and a dependency from a group waits for all of them. A few combinations have no
clear meaning, such as a dependency between a group and its own part; they are not counted and are listed. A group shows the
smallest slack of its parts.

Circles, a calendar without working days and dates beyond the calendar are refused with an error. The work grows evenly with the
number of tasks. The result can be handed to the network view as marks, and the slack of each task is available as a text, in
which a day always means 24 hours of working time.
Nothing is stored or sent.
