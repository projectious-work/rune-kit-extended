# A plan that shows its critical path and its details

## In short

Planners see in the Gantt chart itself which tasks delay the end, how much room the others have, which deadlines and agreed dates
are not kept, and where work on a task pauses. The chart moves nothing by itself.

## What changes

| Topic | Before | After |
|---|---|---|
| Tasks that decide the end | Marked only in the network of tasks | Also marked in the Gantt chart, with the room of the others |
| Deadlines and agreed dates | Not available | Shown on the axis and in words; what is not kept is marked |
| Work with a pause | Two tasks | One task in several parts |
| The look | Thick frames, black phases, many red marks at once | Pale bars with a dark finished part, thin lines, a line below each row |
| Finding a task by number | Not available | Outline numbers such as 2.1, on request |
| Another order | Only the tree of the plan | Also by groups of the application, such as by team |
| Narrow windows and phones | The list of tasks took nearly all of the width | It takes at most 40 percent |

## What it looks like

![The critical path](design/critical.png)

![Details of the tasks](design/details.png)

![On a phone](design/narrow.png)

## What you decide

| Point | What it means |
|---|---|
| Nothing moves by itself | A broken deadline or date is marked, never repaired. |
| A deadline is no limit | A task can end after it; the chart says by how many days. |
| Room is shown for single tasks only | Summary tasks say it in words but have no line on the axis. |
| Groups replace the tree | While tasks are shown by team, the phases are not visible. |
| New texts | They stand apart from the older ones, so applications that list all older texts do not have to change. |

## Terms and idea explained

- **Critical path:** the chain of tasks that decides when the plan ends.
- **Slack:** the time by which a task may slip without moving the end.
- **Constraint:** an agreed date, such as "start no earlier than 3 March".

Example: "Interface" has its deadline on 18 March and ends on 20 March. The chart shows a red flag at 18 March, and the row says
"deadline 18 March missed by 2 days". The task stays where it is.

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
| Applications that want the critical path | Give the rules, such as the working days; without them nothing changes. |
| Applications that match on every event | Nothing, because the list of events was open from the start. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Looking at a plan changes no task. | `GNT-033` |
| What is critical or not kept differs by form and words, not only by color. | `GNT-061`, `GNT-065`, `GNT-071`, `GNT-072` |
| Large plans stay fast. | `GNT-027` |
| On a phone at least 60 percent of the width belong to the time axis. | `GNT-075` |

## The contract in prose

The application gives tasks, dependencies and, if it wants, rules for the critical path. The chart shows tasks as a tree with dates
and beside it a time axis with bars. It can compare the plan with an earlier one, fold phases, change the scale and go to a task.

With rules for the critical path, critical tasks are red with a thicker edge and joined by thicker arrows. Other tasks have a dotted line up to the time at
which they must be finished. Each row says it in words too. The user can hide all of it. If the path cannot be calculated, for example because tasks wait for
each other in a circle, the chart says so.

A task can have a deadline, one agreed date and up to 100 pauses. A pause must lie within the task, with work before and behind it.
In a pause nobody works, so it counts neither for progress nor for the load of people. Deadlines stand on the axis as flags, agreed
dates as brackets that are open to the allowed side. What is not kept turns red and is said in words.

Outline numbers tell the place in the plan and stay the same when tasks are shown by groups. A group is a heading of the chart, not a
task. Tasks of no group stand at the end.

Everything works by keyboard and with a screen reader. Errors name identities and never titles. Nothing is stored.
