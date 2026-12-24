# capacity-analysis: overview (feature, v1)

Non-normative. Requirements (`CPA-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Planners see utilization and over-allocation of resources over time (F-40).

## Parts

1. **Working hours** (`model.time`, `RKE-064`): a `WorkCalendar` may state intervals per weekday and exceptions per
   date. Without them nothing changes. `critical-path` counts them for timed tasks.
2. **Analysis** (`model.plan`): `Capacity` sets the loads of `planning-views@v1` against a capacity that hours,
   exceptions and allocations change, for resources and groups, over any range of days.
3. **View** (`view.planning`): `CapacityView`, a histogram per row and period with the line of the capacity, the
   causes of the selected period, and a table.

## Not in scope

Editing, levelling, hours in the resource, calendar, roadmap and Gantt views, forecasts, several plans (F-41), export,
pending marks (`RKA-085`).

## Design notes

- **The load is that of `planning-views`** (`PLV-004` to `PLV-006`), so both views say the same amount. A share is a
  share of the resource's stated minutes per day, also on a day with shorter hours; that day is then over-allocated.
- **Over-allocation is daily and per resource.** No week, month or group sets room against it.
- **The hours of a date replace the minutes of the resource**, where the calendar states them.

## Open questions for the owner

| No. | Question | Recommendation |
|---|---|---|
| Q1 | With hours, `ResourceView` (frozen) still takes `minutes_per_day` as capacity, so the two views can differ. | A `planning-views@v2` that takes the same capacity |
| Q2 | Should a share scale with the hours of the day (50 % of a short Friday)? | Yes, in that v2, for both views at once |
| Q3 | Work is spread evenly over working days; by hours it would be proportional. | Keep even (`PLV-006`) until v2 |
| Q4 | Should day tasks of `gantt-editing` and `GanttView` show hours? | Later version of those specs |
| Q5 | Selecting a range of several periods? | Not in v1; choose week or month |
