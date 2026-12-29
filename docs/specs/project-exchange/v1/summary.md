# Exchange plans with Microsoft Project

## In short

Users open a file of Microsoft Project as a plan and save a plan so that Project opens it. What one side does not know is
named, never dropped in silence. The application reads and writes the file.

## What changes

| Topic | Before | After |
|---|---|---|
| Plans from Project | Typed again | Opened from an XML file of Project |
| Plans for Project | Typed again | Saved as an XML file |
| What gets lost | Unknown | A list with the kind and the number |

## What it looks like

![A file of Project as a plan](design/exchange.png)

## What you decide

| Point | What it means |
|---|---|
| Only the XML format | Project reads and writes it by "Save as". The usual `.mpp` files are closed and are not read. |
| Dates stay as they are | Every task is written as "manually scheduled", so that Project moves nothing. |
| Deadlines, rules for dates and pauses are taken over | They keep their day. A time of day besides it and "as late as possible" are named after reading. |
| Costs and notes are not taken over | Plans of this library have no place for them. They are named after reading. |
| Tried without Project | Another program reads our files right, and we read its files right. Project itself is not here to try. |

## Terms and idea explained

- **Baseline:** the dates as they were planned first. The first one is exchanged.
- **Pause:** days or hours within a task in which nobody works on it. Project calls such a task split.
- **Loss:** something that the other side has no place for.

Example: Ben opens the plan of a builder. Tasks, links, people and dates are there. A note says: "Costs: 2, Notes: 1".

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |
| Trial with Microsoft Project | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| A plan that is saved and opened again has the same tasks, dates, pauses and links. | `MPX-001` |
| Everything that is left out is named. | `MPX-003`, `MPX-005` |
| A hostile file cannot freeze the application. | `MPX-021` |

## The contract in prose

Reading gives the name of the project, the plan with its tasks, links, people and assignments, the calendar, the first
baseline and the losses. If the file is no project or too large, the application gets an error and keeps what it had.

Project knows times only. A task of whole days is written from the first working minute of its first day to the last one of
its last day, and read back as days. A calendar without hours is written with 8 to 12 and 13 to 17, and that is named too.

Project has no list of pauses. It tells the work of each person over time, and a pause is where that work leaves out working
days. So a pause over a weekend only cannot be told; that is named.

Writing never fails. It gives the text of the file and the losses.
