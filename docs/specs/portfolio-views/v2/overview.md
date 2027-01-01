# portfolio-views: overview (feature, v2)

Non-normative. Requirements (`PFV-NNN`) are in `requirements.md`; names in `interfaces.toml`; changes from v1 in `CHANGES.md`.

## Goal

Planners compare projects, scenarios and shared capacity (F-41, `RKE-102`), and move a project to a time at which its people have
room (F-151).

## Scope and non-goals

1. **Model** (`model.plan`, Cargo feature `planning`): `Portfolio` makes one plan of several projects that share resources;
   `Overview` gives the figures of each project and the conflicts; `Scenario` is a named portfolio.
2. **View** (`view.planning`): `PortfolioView` with the modes projects, scenarios and shared capacity. New in this version: moving a
   project in the shown scenario.

The plan of a portfolio is a `Plan`. A host can also show it in `GanttView`, `RoadmapView` or `CapacityView`.

**Non-goals:** creating, renaming and deleting scenarios and projects in the view, making a project longer or shorter (its plan does
that), several projects at once, proposals to level resources, priorities, budgets and
costs, dependencies between projects, automatic scheduling.

## Success criteria

- On the page `portfolio` of the gallery a planner names the overloaded person, the projects that cause it and the scenario
  that solves it, without instructions.
- There the planner moves a project by dragging, with keys only and with buttons only until nobody is overloaded, and takes it
  back.
- A host shows its projects with fewer than 100 lines of its own code beside its plans.

## Assumptions and dependencies

- `gantt-view@v2` gives deadlines and constraints, `capacity-analysis@v2` the capacity and the overloads.
- The host has the plans of all projects in memory.

## Decisions and alternatives

- **One plan with a summary task for each project**, not a second kind of calculation. Schedule, progress and capacity
  come from the code that a single plan uses, so that both always agree.
- **Identities get the project in front** (`<project>/<task>`, with `/` and `%` of the project escaped). `origin` leads back.
- **A resource is shared by its identity.** Guessing by name would join two people with one name.
- **A scenario is a whole portfolio**, given by the host. A list of differences would need rules for applying it, and the host
  has them already (`PlanChange`, `Plan::applied`).
- **The first scenario is the reference.** A choice of the reference would double the controls for a rare wish.
- **A conflict is a run of days** with the same projects. Days without capacity, such as weekends, do not end it, up to 31 of
  them.
- **The axis covers all scenarios**, so that a bar keeps its place when another scenario is shown.
- **Lines, not a table of the data grid.** Bars and loads need the common axis; the view has no sorting or filtering. The
  host orders the projects.
- **Its texts are a type of their own**, `PortfolioMessages`, so that no host that writes out `Messages` breaks.

- **A project moves as a whole,** in calendar days, so that its parts keep their order and distances. Working days would change the
  length of its tasks.
- **The proposal names the scenario, the project and the days,** not each task; the host applies it with one call.
- **Deadlines and constraints stay,** because they come from outside; the view shows when one is no longer kept.

The first version settled these questions as written:

| Question | Decision |
|---|---|
| Dependencies between projects? | Not in v1; a host can add them to the plan that it shows in the Gantt view |
| Critical path of a portfolio? | `portfolio.plan().critical_path(…)` gives it; the view does not show it |
| Resource groups in the mode shared capacity? | Not shown; `CapacityView` shows them for the same plan |
| Many scenarios? | Columns while they fit, else the ends below each other |

## Risks

| Risk | Level | Response |
|---|---|---|
| Two projects describe one person differently and the host does not know why the portfolio is refused | medium | The error names the identity of the person |
| Many scenarios of large portfolios take memory and time when they are set | low | Work is linear in tasks and assigned days; it is done once when the host gives them |
| Planners read the load of a long period as "enough room" | medium | A period is marked as soon as one of its days is overloaded |
| A project is moved by a slip of the hand | medium | A drag needs four points, the host can take it back or lock projects, and on touch only the chosen one moves |

## Open points

None.

## Release and rollback

Moving is off until a host calls `editable(true)`. Taking it back means removing the call; the portfolio stays as it is.
