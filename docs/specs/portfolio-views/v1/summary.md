# Comparing projects, scenarios and shared people

## In short

Planners see several projects on one time axis, compare "what if" versions of them side by side and find the days on which the
projects together ask too much of a person. The view shows and compares; it changes nothing.

## What changes

| Topic | Before | After |
|---|---|---|
| Several projects | One chart for each | One line for each project on a common axis |
| "What if" questions | Compare two charts by eye | The end of each project in every scenario, with the difference in days |
| People who work in several projects | Overload is visible only within one project | Overload over all projects, with the projects that cause it |

## What it looks like

![Projects](design/projects.png)

![Scenarios](design/scenarios.png)

![Shared people](design/capacity.png)

## What you decide

| Point | What it means |
|---|---|
| The application makes the scenarios | The view compares them; it does not invent or change any. |
| The first scenario is the measure | All differences are counted against it. |
| A person has one identity | The same person must be described the same way in each project, or the portfolio is refused. |
| No order of importance | If two projects overload a person, both are named; the view does not say which one should give way. |
| Projects are opened by the application | A button and the Enter key report the wish. |

## Terms and idea explained

- **Portfolio:** several projects that are looked at together.
- **Scenario:** a version of all projects, such as "the app begins three weeks later".

Example: the website and the app both need Mira from 16 March on. In the scenario "Plan" Mira has 15 days with too much work. In the
scenario "App later" there are none, but the app ends 21 days later.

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
| Applications that want the view | Give the plans of the projects, one set for each scenario. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Tasks of different projects are never mixed up. | `PFV-001` |
| An overload names the person, the days, the amount and the projects. | `PFV-005`, `PFV-031` |
| Every end is compared with the same first scenario. | `PFV-013`, `PFV-020` |
| Everything works by keyboard and on a phone. | `PFV-040`, `PFV-042` |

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

A chosen line names its conflicts below, up to five and the number of the others. What is wrong has a sign and words, not only a
color. In a narrow window everything of a line stands below its name.

A portfolio has at most 10,000 projects. The view stores nothing and asks for no time of day.
