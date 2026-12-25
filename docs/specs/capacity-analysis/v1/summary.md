# Who has too much work, and when

## In short

Planners see for each person and team how full the days, weeks and months are. Where someone has more work than time, the view
marks it and names the tasks. Working hours, days off and part-time shares are taken into account.

## What changes

| Topic | Before | After |
|---|---|---|
| Load of people | Amounts per day against fixed minutes | Share of the real capacity per day, week and month |
| Working hours | Only whole working days | Hours per weekday and exceptions for single dates |
| Too much work on one day | Can vanish in a free week | Marked, even if the week as a whole has room |
| Causes | Searched by hand | Tasks and amounts below the selected period |

## What it looks like

![Capacity of a team by week](design/capacity.png)

## What you decide

| Point | What it means |
|---|---|
| Too much is judged per day and person | A free Friday does not make up for ten hours on Monday, and a free colleague does not either. |
| The older resource view stays as it is | It keeps counting fixed minutes per day, so with stated hours the two views can differ until its next version. |
| A share counts of the full day | 50 % on a short Friday is half of a normal day and can therefore be too much. |
| Work is spread evenly over the days | Not in proportion to the hours of each day. |
| Shown only, not solved | The view does not move work to other people or days. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| An overloaded day is never hidden by an average. | `CPA-024` |
| Days, weeks and months add up. | `CPA-026` |
| Each overload names its causes. | `CPA-025`, `CPA-033` |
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

The view has a row for each team and person and a column for each day, week or month. A bar shows the load, a line the capacity, and
a text the share in percent. An overloaded period differs by sign, text and border, not only by color. Buttons and keys lead to the
next and the previous one. A selected period shows its figures, the overloaded days and the tasks with their amounts. The same
figures are available as a table and as a summary.

The view changes nothing and does not ask for the time; the application says what today is. Errors name identities, never
people's names. Analyses that are too large are refused. Nothing is stored or sent.
