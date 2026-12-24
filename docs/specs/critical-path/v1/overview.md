# critical-path: overview (feature, v1)

Non-normative. Requirements (`CRP-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Planners see which tasks delay the end of a plan, under stated calendar rules (F-31).

## Parts

1. **Model** (`model.plan`, Cargo feature `planning`): `Plan::critical_path` gives earliest and latest times, total
   and free slack, critical tasks and links, the end, and the dependencies the dates contradict. Pure Rust.
2. **Use in views**: `CriticalPath::marks` gives the `Critical` marks of `task-network`; `slack_text` gives the slack
   of a task in words. No view is changed.

## Not in scope

Rescheduling, resource levelling, deadlines and negative slack, working hours, several calendars, slack in the Gantt
view.

## Design notes

- **The dates of the plan are lower bounds** ("start no earlier than"). A planner who placed a task later than its
  predecessors need did so on purpose; ignoring that would report slack against a plan nobody has, and put tasks
  without dependencies at the start. The room before such a task is slack of its predecessors.
- **The end is the earliest finish of the whole plan**, shared by all chains. So slack is never negative; dates that
  break a dependency push the earliest times instead and are listed.
- **Working time** is the only axis: durations, lags, leads and slack count working days of 24 hours. A lag of
  "2 days" after a Friday ends after Tuesday.
- **A summary task is two gates** (start and finish) in the graph, so both passes stay linear.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| C1 | `gantt-view@v1` is frozen: how is slack shown in the Gantt view? | A later version adds marks and slack text to the rows and their names |
| C2 | Some lags are elapsed time (curing concrete), not working time. | Keep working time in v1; later a flag on the dependency |
| C3 | Working hours (`RKE-064`) are not in `WorkCalendar`; a timed task counts 24 hours of each working day. | Accept; add hours with a later version of `model.time` |
| C4 | `gantt-editing` counts lags in elapsed time, this feature in working time, so their lists of broken dependencies can differ. | Let a later `gantt-editing` take the calendar |
| C5 | Should a deadline of the host give negative slack? | Not in v1 |
| C6 | `view.planning` of the architecture does not list `slack_text`. | Additive; list it in the next architecture version |
