# Appointments by the hour in a day or a week

## In short

Users see their appointments at the time at which they take place and move them there. A day, a work week, a week and a
month share one component. A column beside it has a search, a small month and the categories. It works with pointer, finger, keyboard and screen reader, on a desktop and on a phone.

## What changes

| Topic | Before | After |
|---|---|---|
| Time of day | The calendar shows tasks by day only | Appointments stand at their hour |
| Two at the same time | Not to be seen | They stand beside each other |
| Moving an appointment | Not possible in a calendar | By pointer, finger, keys or buttons; the application decides |
| Time zones | One zone | Any zone, and a second one beside it |
| Finding the way | By buttons and keys | Also by a small month, a search, categories and a date |
| Short appointments | One line high | A finer time scale gives them room |

## What it looks like

![A week by the hour](design/week.png)

![The same week on a phone](design/week-phone.png)

![An appointment on its way](design/drag.png)

![The column beside the calendar](design/side.png)

## What you decide

| Point | What it means |
|---|---|
| The application decides each change | The calendar proposes one; until the answer the appointment stays where it was. |
| Steps of 15 minutes | A moved appointment starts at a quarter of an hour, counted from where it was. |
| A phone shows part of a week | Three or four days have room; the buttons go on by as many days. |
| A finger scrolls first | Only a chosen appointment can be dragged by a finger, so that scrolling changes nothing by mistake. |
| Finer scales make the day longer | At five minutes a day is about six times as high; the calendar scrolls. |
| Overlaps are allowed | A person may have two at once. The proposal names those that need the same room or person; the view for bookings refuses them. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| An appointment never changes without a yes of the application. | `CHR-030`, `CHR-037` |
| Everything that a drag does can be done with keys and buttons. | `CHR-033` |
| Moving over the change of the clocks keeps the time of day. | `CHR-003` |

## The contract in prose

The application gives a schedule and a time zone. The calendar shows a day, a work week, a week, a month, an agenda or a year and says
where the user went, what they chose and what they want to change. A day and a week have the hours at the left. They begin with
the hours of work. What lasts whole days stands in a line above.

Appointments at the same time stand beside each other. Where more are at once than have room, a button says how many there are
and opens the day. A line shows the present time, if the application gives it.

A press chooses an appointment, the next one opens it. A drag moves it, and a drag at its start or end makes it longer or shorter. M, S
and E do the same by keys, and buttons below the calendar do it by press. Escape gives a change up.

The calendar never changes the schedule. It sends one proposal, marks the appointment as waiting, and the application accepts
or refuses it with a reason that the user reads.
