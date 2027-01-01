# portfolio-views: requirements (feature, v2)

Normative, *EARS* style. IDs `PFV-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Model

- **PFV-001** A `Portfolio` SHALL join projects (identity, name, `Plan`) to one plan in which each project is a summary task
  with its tasks below it. Identities of tasks, dependencies and assignments SHALL stay apart between projects, whatever
  characters they have; a task without any SHALL be refused with `duplicate_id`. The portfolio SHALL lead from a task
  of its plan back to the project and the task there.
- **PFV-002** Resources with one identity SHALL be one resource. A repeated project and a resource that two projects describe
  differently SHALL give `duplicate_id`, and more than 10,000 projects `limit_exceeded`.
- **PFV-003** An `Overview` SHALL give for each project the first day and the day after the last one, the finished share
  (`GNT-005`), the number of tasks without children, the assigned work and the number of days on which it takes part in an
  over-allocation, and the first and last day of all projects.
- **PFV-004** A project without a date SHALL have no days, and the difference to it SHALL be none.
- **PFV-005** A conflict SHALL be days in a row on which one resource is over-allocated (`CPA-024`) by the same projects, with
  the resource, its first and last day, the number of overloaded days, the excess and the projects. Up to 31 days without
  capacity SHALL not end it; a day with capacity and without overload SHALL.
- **PFV-006** An `Overview` SHALL count for each project the tasks that miss their deadline or break their constraint
  (`GNT-072`).

## View

- **PFV-010** In the mode projects the view SHALL show a line for each project of the shown scenario with its name, first and
  last day, finished share, a bar on a time axis with the finished part, and in words the days with too much work and the
  dates that are not kept, where there are any.
- **PFV-011** The bar SHALL have a mark above it on the days of its conflicts.
- **PFV-012** All lines SHALL share one axis over the days of all scenarios, with columns of days, weeks, two weeks or months,
  the smallest that have room for a figure, and at most 60 of them.
- **PFV-013** Where there is more than one scenario, the user SHALL be able to choose the shown one, reported as
  `ScenarioChanged`. While it is not the first, each project SHALL have a thin line for its time in the first scenario, with
  a legend, and SHALL say by how many days its end differs.
- **PFV-020** In the mode scenarios the view SHALL show for each project of any scenario, and for all projects together,
  the last day in each scenario, by how many days it differs from the first scenario and a sign where a day is overloaded
  or a date is not kept. A project that a scenario does not have SHALL say so.
- **PFV-030** In the mode shared capacity the view SHALL show a line for each resource with its used share, its load in percent
  for each column of the axis and the number of overloaded days. A column with an overloaded day SHALL be marked by a sign
  and not only by color.
- **PFV-031** For the current line the view SHALL name its conflicts with resource, days, excess and projects, at most five and
  the number of the others, or say that there is none. In the mode scenarios these are the conflicts of all scenarios,
  each with the name of its scenario.
- **PFV-032** The view SHALL change no plan itself (`PFV-058`). Opening the current project, by Enter or a button, SHALL report `Activated`.

- **PFV-033** The modes SHALL be segments of one control. The choice of the scenario and the button that opens a project SHALL
  stand beside them as far as they have room, and otherwise in a menu.

## Moving projects

- **PFV-050** `Portfolio::moved` SHALL give the portfolio in which all dated tasks of one project are later by a number of days, or earlier for
  a number below zero. Wall-clock times SHALL stay, also over a change of the clock; deadlines, constraints and the other
  projects stay as they are. An unknown project SHALL give `unknown_id`, a time outside the calendar `limit_exceeded` with the name
  `calendar`, and nothing changes.
- **PFV-051** In the mode projects, where the host turns it on, the user SHALL be able to drag the bar of a project to another time. While
  it is held, the old bar SHALL be pale, a dashed one SHALL show the new time, the axis SHALL not move, and the view SHALL say the
  new dates, by how many days the project is later or earlier, and how the number of its overloaded days changes.
- **PFV-052** A press without a drag SHALL make the project current, as before.
- **PFV-053** The same SHALL be possible by keys and by buttons, in steps of a day and of a week. Each step SHALL be announced.
- **PFV-054** A project without a date, a locked and a pending project SHALL not move, and the view SHALL say why.
- **PFV-055** Only the shown scenario SHALL change. The figures of all lines SHALL be those of the preview, in portfolios of at most
  2,000 tasks; in larger ones they follow the answer of the host.
- **PFV-056** Moving SHALL be off unless the host turns it on; while it is off, and in the other modes, the keys, drags and buttons
  of this section SHALL not be there.
- **PFV-057** On touch a finger SHALL scroll, except on the bar of the current project, which it moves; a bar SHALL be at least as high
  to touch as a control. In a view narrower than the breakpoint `medium` of the `Design` the buttons SHALL stand below the lines.
- **PFV-058** Each completed move that changes something SHALL report exactly one `PortfolioProposal` to `on_proposal`; Escape and a
  cancelled drag SHALL report none. Until the host answers, the bar SHALL have a dashed outline in the paint role `pending`. A
  refusal SHALL show its reason, and a number that is not open SHALL give `Stale`.

## Access and states

- **PFV-040** The lines SHALL be one tab stop with the keys of `keys`, a list with a name whose current entry is marked and
  announced. The name of an entry SHALL say everything that its line shows.
- **PFV-041** The view SHALL build only the lines near the shown part, whatever the number of projects (`RKA-049`).
- **PFV-042** In a view narrower than the breakpoint `medium` of the `Design`, and in the mode scenarios where the columns do
  not fit, everything of a line SHALL stand below its name within the width of the view.
- **PFV-043** A view without projects or resources SHALL say so, and loading or failed data SHALL show the preset of
  `view.patterns`. Scenarios with a repeated identity SHALL be refused, and nothing changes.
- **PFV-044** Every text SHALL come from `PortfolioMessages` or `Messages`; dates SHALL be replaceable by the host (`RKA-041`)
  and otherwise be written as in the other views, such as `2 Mar 2026`.

## Quality

- **Functional suitability (correctness):** the overloaded days of a portfolio agree with those of `Capacity` for its plan in
  100 % of the tests (`PFV-003`, `PFV-005`).
- **Interaction capability (accessibility):** 100 % of the actions work by keyboard, and at 390 points width no part of a line is
  outside the view (`PFV-040`, `PFV-042`).
- **Performance efficiency (resource use):** 200 projects build fewer than 60 lines in a window of 420 points height
  (`PFV-041`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the plans of the host may come from anyone. *Tampering:* the joined plan
passes all checks of a plan, and a project cannot take the identity of a part of another one (`PFV-001`); the view changes
nothing itself, and the host checks and authorizes each proposal (`PFV-058`, `RKE-014`). *Denial of service:* the number of projects is limited (`PFV-002`), the limits of `capacity-analysis` hold
for the days, and only shown lines are built (`PFV-041`); the host limits the number of tasks and scenarios of untrusted data.
*Information disclosure:* errors name identities only (`RKA-060`); the view shows the names of projects and people that the host
gives, so the host leaves out what a user may not see. *Spoofing*, *repudiation* and *elevation of privilege* do not apply: events
stay in the process of the host.

**Data and class:** names of projects and people, dates and work, in memory only; class set by the host. The load of a person can be
personal data. **Retention and deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
