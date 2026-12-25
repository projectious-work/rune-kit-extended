# capacity-analysis: overview (feature, v1)

Non-normative. Requirements (`CPA-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Planners see utilization and over-allocation of resources over time (F-40).

## Scope and non-goals

1. **Working hours** (`model.time`, `RKE-064`): a `WorkCalendar` may state intervals per weekday and exceptions per
   date. Without them nothing changes. `critical-path` counts them for timed tasks.
2. **Analysis** (`model.plan`): `Capacity` sets the loads of `planning-views@v1` against a capacity that hours,
   exceptions and allocations change, for resources and groups, over any range of days.
3. **View** (`view.planning`): `CapacityView`, a histogram per row and period with the line of the capacity, the
   causes of the selected period, and a table.

**Deviation from the architecture:** `RKA-085` asks planning views to mark items that wait for an answer. This view does
not: it shows sums of many tasks, and `ResourceView` already marks them. A later version can add it.

**Non-goals:** editing, levelling, hours in the resource, calendar, roadmap and Gantt views, forecasts, several plans (F-41), export,
pending marks (`RKA-085`).

## Success criteria

- On the gallery's page a planner finds every over-allocated week of a person and the tasks that cause it.
- The amounts equal those of the resource view of `planning-views` for the same plan.
- A plan without stated hours has the same critical path as before (`CPA-004`, `CPA-011`).

## Assumptions and dependencies

- `planning-views` and `gantt-view` are frozen and built; their loads are used unchanged.
- `critical-path@v1` is delivered in the same release and counts the hours.
- The host knows working hours, days off and shares of its people, and may show them to the reader.

## Decisions and alternatives

- **The load is that of `planning-views`** (`PLV-004` to `PLV-006`), so both views say the same amount. A share is a
  share of the resource's stated minutes per day, also on a day with shorter hours; that day is then over-allocated.
- **Over-allocation is daily and per resource.** No week, month or group sets room against it.
- **The hours of a date replace the minutes of the resource**, where the calendar states them.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| With hours, `ResourceView` (frozen) still takes `minutes_per_day` as capacity, so the two views can differ. | A `planning-views@v2` that takes the same capacity |
| Should a share scale with the hours of the day (50 % of a short Friday)? | Yes, in that v2, for both views at once |
| Work is spread evenly over working days; by hours it would be proportional. | Keep even (`PLV-006`) until v2 |
| Should day tasks of `gantt-editing` and `GanttView` show hours? | Later version of those specs |
| Selecting a range of several periods? | Not in v1; choose week or month |

## Risks

| Risk | Level | Response |
|---|---|---|
| With stated hours, the resource view and this view show different capacities, because the resource view is frozen | medium | Stated in the summary; `planning-views@v2` takes the same capacity |
| A share of 50 % on a short day looks over-allocated, because it counts of the full day | medium | Stated in the summary; changes for both views together |
| Load and leave of people are personal data shown on screen | medium | The host decides who sees the view; nothing is stored or sent |

## Open points

None. The questions of the draft are settled above.

## Release and rollback

`Messages` gets more fields. A host that writes out all of them ends the list with `..Messages::default()`; other hosts
have to do nothing, because the component is used only where a host asks for it. It is taken back by a release without it; no stored data depend on it. Calendars without stated hours behave as
before.
