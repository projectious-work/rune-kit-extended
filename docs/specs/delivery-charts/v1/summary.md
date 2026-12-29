# Charts that show how the work of a team moves

## In short

Teams see from simple records of their work items how much is left, how much is done, how long an item takes and how much is
finished each week. The library computes these five charts and lists the records that it had to leave out.

## What changes

| Topic | Before | After |
|---|---|---|
| Charts of a team's work | Each application computes them itself | Five ready charts from one list of records |
| Records with wrong dates | Would distort a chart unnoticed | Left out and named with the reason |
| Reading without the picture | Table and keys for the other charts | The same for these five |

## What it looks like

![Burn-down chart of a sprint](design/burn-down.png)

![Cumulative flow over ten weeks](design/cumulative-flow.png)

![Cycle time with percentiles](design/cycle-time.png)

## What you decide

| Point | What it means |
|---|---|
| Calendar days | Cycle time counts all days, also weekends, because that is how long someone waits. |
| No history | A reopened item is shown as it stands today; the report names it. |
| No forecast | The charts do not say when the work will be done. |
| No zoom in the flow | The application chooses the range of days that is shown. |
| New texts | An application that lists every text of the library itself has to add the new ones, or it no longer compiles. |

## Terms and idea explained

- **Burn-down and burn-up:** the first shows the work that is left, the second the work that is done.
- **Cumulative flow:** each item is waiting, in progress or done. If the band "in progress" grows wider, more is started than
  finished.
- **Cycle time:** the days from start to finish of one item. "85 % within 13 days" means that 85 of 100 items took 13 days or
  less.
- **Throughput:** the number of items finished in a week.

Example: an item that is started on Monday and finished on Wednesday has a cycle time of three days.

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
| Nothing disappears silently: left out records are listed with the reason, ten by name and the rest as a number. | `DLV-005`, `DLV-006`, `DLV-044` |
| A week without finished work is shown as empty, not skipped. | `DLV-032` |
| Days in the future are never drawn as if they were known. | `DLV-013`, `DLV-021` |
| Each value can be read in a table. | `DLV-040`, `DLV-041` |

## The contract in prose

The application gives one record for each work item: when it was created, and, as far as known, when it was started, finished
and removed, and how many points it has. It also gives the range of days, the day up to which it knows the facts, and whether
items or points are counted. The library uses calendar dates only and never asks for the time.

A record that contradicts itself, for example one that was finished before it was started, is left out of all charts and
listed with the reason; each line names up to ten and says how many more there are. Reopened items, finished items without a start, and items without points are listed too.

Burn-down and burn-up show the values at the end of each day, beginning with the evening before the range. Work that was added
or removed later is shown. The ideal line falls evenly over the working days of the application's calendar and stays level on
other days. The actual line ends where the knowledge ends.

The cumulative flow puts each item into exactly one of three bands: waiting, in progress or done. A day without a change repeats
the day before. The bands differ by their edges and not only by color.

Cycle time counts the days from start to finish, both included. Lines show within how many days a chosen share of the items was
finished. Throughput counts finished items per day or per week from Monday to Sunday; empty periods stay visible, and a week
that is cut by the range or by the day of knowledge is marked.

All charts can be used by keyboard, have a table and describe themselves in text. More than 100,000 records or 3,660 days are
refused. Nothing is stored or sent.
