# capacity-analysis: overview (feature, v2)

Non-normative. Requirements (`CPA-NNN`) are in `requirements.md`; names in `interfaces.toml`; changes from v1 in `CHANGES.md`.

## Goal

Planners see utilization and over-allocation of resources over time (F-40), and move the work that causes it (F-151).

## Scope and non-goals

1. **Working hours** (`model.time`, `RKE-064`): a `WorkCalendar` may state intervals per weekday and exceptions per
   date. Without them nothing changes. `critical-path` counts them for timed tasks.
2. **Analysis** (`model.plan`): `Capacity` sets the loads of `planning-views@v1` against a capacity that hours,
   exceptions and allocations change, for resources and groups, over any range of days.
3. **View** (`view.planning`): `CapacityView`, a histogram per row and period with the line of the capacity, the
   causes of the selected period, and a table.

4. **Changing work** (new in this version): the same actions and proposals as in `planning-views@v3`, over the same assignments.

**Non-goals:** automatic levelling, changing hours per day or allocations, hours in the resource, calendar, roadmap and Gantt views, forecasts, several plans (F-41), export.

## Success criteria

- On the gallery's page a planner finds every over-allocated week of a person and the tasks that cause it.
- The amounts equal those of the resource view of `planning-views` for the same plan.
- There the planner moves such work or gives it to someone else and sees the week change before anything is proposed.
- A plan without stated hours has the same critical path as before (`CPA-004`, `CPA-011`).

## Assumptions and dependencies

- `planning-views` and `gantt-view` are frozen and built; their loads are used unchanged.
- `critical-path@v1` is delivered in the same release and counts the hours.
- The host knows working hours, days off and shares of its people, and may show them to the reader.

## Decisions and alternatives

- **The load is that of `planning-views`** (`PLV-004` to `PLV-006`), so both views say the same amount. A share is a
  share of the resource's stated minutes per day, also on a day with shorter hours; that day is then over-allocated.
- **Over-allocation is daily and per resource.** No week, month or group sets room against it.
- **Changing work is that of the resource view,** with the same proposal, keys and texts, so a host answers both with the same
  code. V moves here, because M shows months.
- **The hours of a date replace the minutes of the resource**, where the calendar states them.

The first version settled these questions as written:

| Question | Decision |
|---|---|
| With hours, `ResourceView` still takes `minutes_per_day` as capacity, so the two views can differ. | Still open work for a later version of `planning-views` |
| Should a share scale with the hours of the day (50 % of a short Friday)? | Yes, in that version, for both views at once |
| Work is spread evenly over working days; by hours it would be proportional. | Keep even (`PLV-006`) until then |
| Should day tasks of `gantt-editing` and `GanttView` show hours? | Later version of those specs |
| Selecting a range of several periods? | Not in v1; choose week or month |

## Risks

| Risk | Level | Response |
|---|---|---|
| With stated hours, the resource view and this view show different capacities, because the resource view takes fixed minutes | medium | Stated in the summary; a later version takes the same capacity |
| A share of 50 % on a short day looks over-allocated, because it counts of the full day | medium | Stated in the summary; changes for both views together |
| Load and leave of people are personal data shown on screen | medium | The host decides who sees the view; nothing is stored or sent |
| Work is moved by a slip of the hand | medium | A drag needs four points, the host can take it back or lock tasks, and on touch only the chosen task moves |

## Open points

None. The questions of the draft are settled above.

## Release and rollback

Changing work is off until a host calls `editable(true)`. Taking it back means removing the call; the plan stays as it is.
