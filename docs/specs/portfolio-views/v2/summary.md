# Comparing projects, scenarios and shared people

## In short

Planners see several projects on one time axis, compare "what if" versions of them side by side and find the days on which the
projects together ask too much of a person. New in this version: they move a project to another time right there and see at once
whether its people have room.

## What changes

| Topic | Before | After |
|---|---|---|
| The time of a project | For reading | Drag its bar, or use keys and buttons |
| The effect on shared people | A new scenario from the application | The overloaded days follow while the bar is held |

## What it looks like

![A project is being moved](design/moving.png)

![Projects](design/projects.png)

![Scenarios](design/scenarios.png)

## What you decide

| Point | What it means |
|---|---|
| Moving is off by default | An application switches it on, and can lock single projects. |
| A project moves as a whole | Its tasks keep their order and distances; dates promised to others stay, and the view shows when one is no longer kept. |
| Only the shown scenario changes | The application makes the scenarios; the view compares them. |
| The first scenario is the measure | All differences are counted against it. |
| A person has one identity | The same person must be described the same way in each project, or the portfolio is refused. |
| No order of importance | If two projects overload a person, both are named; the view does not say which one should give way. |
| Projects are opened by the application | A button and the Enter key report the wish. |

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
| Applications that want it | Switch it on and answer the proposals. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Tasks of different projects are never mixed up. | `PFV-001` |
| An overload names the person, the days, the amount and the projects. | `PFV-005`, `PFV-031` |
| Every end is compared with the same first scenario. | `PFV-013`, `PFV-020` |
| Everything works by keyboard and on a phone. | `PFV-040`, `PFV-042`, `PFV-053`, `PFV-057` |
| Each move is one proposal, and the view changes nothing itself. | `PFV-058`, `PFV-032` |

## The contract in prose

The application gives projects, each with a name and its own plan of tasks, people and assignments. Together they are a portfolio.
Tasks keep their project even if two projects use the same identity. People with the same identity are one person. A project that
occurs twice, or a person whom two projects describe differently, is refused.

For each project the library says first and last day, finished share, amount of work, dates that are not kept and days with too much
work. Too much work is judged per person and day over all projects. Days in a row with the same projects are one conflict; days off
do not end it.

The view has three modes. "Projects" shows a line with a bar for each project on a common axis, which stays the same for all
scenarios. If another scenario than the first is shown, a thin grey line gives the time of the first, and the end says how many days
earlier or later it is. "Scenarios" shows the ends in all scenarios side by side and a line for all projects together. "Shared
capacity" shows for each person how much of the time is used, period by period.

Where the application switches it on, the bar of a project can be dragged to another time, or moved with keys and buttons by days and
weeks. The old bar is pale, a dashed one shows the new time, and a line says the new dates and how the number of overloaded days
changes. Letting go proposes the move for the shown scenario only. The application decides, and a refusal shows its reason.

A chosen line names its conflicts below, up to five and the number of the others. What is wrong has a sign and words, not only a
color. In a narrow window everything of a line stands below its name.

A portfolio has at most 10,000 projects. The view stores nothing and asks for no time of day.
