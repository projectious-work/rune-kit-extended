# planning-views: overview (feature, v1)

Three views over the same `Plan` as the Gantt view (`RKE-041`), controlled by the host and for reading only:

- **ResourceView:** resources against their capacity, day by day or week by week, with over-allocation and the tasks
  that cause it.
- **CalendarView:** a month or a week of days, with tasks across the days.
- **RoadmapView:** lanes of bars on a coarse axis (month, quarter, year) with milestones.

They share the selection with the Gantt view by task identity: each state has `current()` and `go_to(&Id)`, and the
host passes the identity on.

## Not in v1

Editing in these views, rescheduling or leveling of resources, hours within a day (a day is the smallest unit), partial
working days (the capacity of a working day is one number for a resource), grouping of the calendar by resource, export.

## Deviations from the architecture

- **`RKA-034`:** the three views do not use the engine's time scale, viewport, scene or hit testing. They place Rune
  elements themselves (cells, day bars, marks), so that each item is an element with a role and a name; of the plot
  engine they take only the input of the wheel.
- **`RKA-026`, addition:** the error codes `invalid_capacity` and `invalid_units` are not in the `[[error]]` list of
  the architecture catalog. Its next version should name them.

## Open questions

| No. | Question | Recommendation |
|---|---|---|
| Q1 | A button or key that goes to the next over-allocation? | Yes, in v2; in v1 the user pages through time. |
| Q2 | Spread work by working hours or evenly over working days? | Evenly over days (v1); hours need a calendar with hours. |
| Q3 | Capacity that changes over time (part time, leave)? | Leave is a holiday of the resource's calendar (v1); other changes later. |
| Q4 | Elapsed time of a timed task as work? | No: work is stated or is a share of capacity (`PLV-003`). |
