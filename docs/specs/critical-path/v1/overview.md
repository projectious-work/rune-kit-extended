# critical-path: overview (feature, v1)

Non-normative. Requirements (`CRP-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Planners see which tasks delay the end of a plan, under stated calendar rules (F-31).

## Scope and non-goals

1. **Model** (`model.plan`, Cargo feature `planning`): `Plan::critical_path` gives earliest and latest times, total
   and free slack, critical tasks and links, the end, and the dependencies the dates contradict. Pure Rust.
2. **Use in views**: `CriticalPath::marks` gives the `Critical` marks of `task-network`; `slack_text` gives the slack
   of a task in words. No view is changed.

**Non-goals:** rescheduling, resource levelling, deadlines and negative slack, several calendars, slack in the Gantt view.

## Success criteria

- For the plans of the tests, calculated by hand, every slack and every critical task agrees.
- A planner names the tasks that delay the release on the gallery's page without calculating.
- Moving a task later by its total slack does not move the end; one day more does (model tests).

## Assumptions and dependencies

- `gantt-view` is frozen and built and refuses plain cycles; `task-network@v1` shows the marks.
- Working hours of a calendar come with `capacity-analysis@v1`, which is delivered in the same release.
- The Cargo feature `planning` is on.

## Decisions and alternatives

- **The dates of the plan are lower bounds** ("start no earlier than"). A planner who placed a task later than its
  predecessors need did so on purpose; ignoring that would report slack against a plan nobody has, and put tasks
  without dependencies at the start. The room before such a task is slack of its predecessors.
- **The end is the earliest finish of the whole plan**, shared by all chains. So slack is never negative; dates that
  break a dependency push the earliest times instead and are listed.
- **Working time** is the only axis: durations, lags, leads and slack count working days of 24 hours, or the
  stated hours where the calendar has them (`capacity-analysis@v1`). A lag of "2 days" after a Friday ends after Tuesday.
- **A summary task is two gates** (start and finish) in the graph, so both passes stay linear.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| `gantt-view@v1` is frozen: how is slack shown in the Gantt view? | Not in v1; a later version of that view adds marks and slack text |
| Some lags are elapsed time (curing concrete), not working time. | Working time in v1; later a flag on the dependency |
| Do working hours count? | Yes for timed tasks, where the calendar states them (`CRP-011`); tasks of days keep their days |
| `gantt-editing` counts lags in elapsed time, this feature in working time, so their lists of broken dependencies can differ. | Accepted; a later `gantt-editing` takes the calendar |
| What is a day in the slack text? | 24 hours of working time, also where the calendar states shorter hours (`CRP-051`); a later version can take the hours of the calendar |
| Should a deadline of the host give negative slack? | Not in v1 |
| `view.planning` of the architecture does not list `slack_text`. | Additive; the next architecture version lists it |

## Risks

| Risk | Level | Response |
|---|---|---|
| Gantt view and critical path count a delay between tasks differently, elapsed time against working time | medium | Stated in the summary; a later version of the Gantt editing takes the calendar |
| Planners do not expect their own dates to count as the earliest possible start | medium | The rule stands first in the design notes and in the summary |
| Dates that contradict the dependencies give surprising results | low | Every contradicted dependency is listed |

## Open points

None. The questions of the draft are settled above.

## Release and rollback

`Messages` gets more fields. A host that writes out all of them ends the list with `..Messages::default()`; other hosts
have to do nothing, because the component is used only where a host asks for it. It is taken back by a release without it; no stored data depend on it.
