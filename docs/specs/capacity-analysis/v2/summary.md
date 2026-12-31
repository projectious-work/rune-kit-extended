# Who has too much work, and when

## In short

Planners see for each person and team how full the days, weeks and months are. Where someone has more work than time, the view
marks it and names the tasks. Working hours, days off and part-time shares are taken into account.
New in this version: they move the work right there, and the bars show the effect before anything is proposed.

## What changes

| Topic | Before | After |
|---|---|---|
| Work in an overloaded week | For reading | Drag it to another week or to someone else, change its amount, add a person |
| The effect of a change | Seen after the change | All bars count it while the work is held |
| Tasks that wait for an answer | Not marked | Marked with a dashed line |

## What it looks like

![Capacity of a team by week](design/capacity.png)

![Work is moved in the capacity view](design/moving.png)

## What you decide

| Point | What it means |
|---|---|
| Too much is judged per day and person | A free Friday does not make up for ten hours on Monday, and a free colleague does not either. |
| The older resource view stays as it is | It keeps counting fixed minutes per day, so with stated hours the two views can differ until its next version. |
| A share counts of the full day | 50 % on a short Friday is half of a normal day and can therefore be too much. |
| Work is spread evenly over the days | Not in proportion to the hours of each day. |
| Changing is off by default | An application switches it on for this view. |
| Nothing is solved by itself | People move the work; the view does not propose a solution. |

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
| Applications that want changes | Switch them on and answer the proposals, as for the resource view. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| An overloaded day is never hidden by an average. | `CPA-024` |
| Days, weeks and months add up. | `CPA-026` |
| Each overload names its causes. | `CPA-025`, `CPA-033` |
| Each action gives one proposal, and nobody has to drag. | `CPA-058`, `CPA-052` |
| Plans without stated hours give the same results as before. | `CPA-004`, `CPA-011` |

## The contract in prose

A working calendar can state hours for each weekday, for example 8 to 12 and 13 to 17, and exceptions for single dates: a day off or
other hours. An exception wins over weekday and holiday. Hours that overlap are refused. A calendar without hours behaves as
before. When the clocks change, no working time is gained or lost.

Where hours are stated, the critical path counts only the time within them for tasks with a time of day. Tasks that are planned in
days keep their days.

The analysis sets the work of each person against the capacity of each day. The capacity comes from the calendar, or else from the
stated minutes per day, times the share that the person works, for example 80 percent. On a day off it is zero. A person is
overloaded on a day if the work exceeds the capacity. A week, a month or a team is marked as soon as one of its days and people is
overloaded; room elsewhere does not count against it.

The view has a row for each team and person and a column for each day, week or month. The track of a bar is
the capacity, its filled part the load, and a text gives the share in percent. An overloaded period differs by sign, text and a red
part after the end of the track, not only by color. Buttons and keys lead to the
next and the previous one. A selected period shows its figures, the overloaded days and the tasks with their amounts. The same
figures are available as a table and as a summary.

Where the application switches it on, work can be dragged to other periods or into the row of someone else, or changed with buttons and
keys, as in the resource view. While it is held, dashed boxes show the new place and all bars count it. A change is one proposal,
and the application decides. A refusal shows its reason.

The view does not ask for the time; the application says what today is. Errors name identities, never
people's names. Analyses that are too large are refused. Nothing is stored or sent.
