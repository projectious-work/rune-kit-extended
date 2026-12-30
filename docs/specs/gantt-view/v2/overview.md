# gantt-view: overview (feature, v2)

Non-normative. Requirements (`GNT-NNN`) are in `requirements.md`; names in `interfaces.toml`; changes from v1 in `CHANGES.md`.

## Goal

Users read a task tree with milestones, progress and dependencies on a calendar axis (`RKE-038`, `RKE-039`,
`RKE-062`). They see critical tasks and slack where they edit the plan (F-76), and outline numbers, deadlines,
constraints, split tasks and groups (F-89, `RKE-102`).

## Scope and non-goals

`model.plan` describes tasks and dependencies, checks them, computes what the summary tasks span and lays the bars
out. `view.planning` has `GanttView`: a tree at the left, the calendar axis at the right, one vertical scroll position
for both. The critical path comes from `critical-path@v1`; the view shows it.

**Non-goals:** editing (`gantt-editing@v2`), resources (`planning-views`, `capacity-analysis`), automatic scheduling,
export, serialization of the view state, decorations of the host. The view reads only.

## Success criteria

- On the page `planning` of the gallery a planner names the critical tasks, the missed deadline and the split task
  without instructions.
- The marks for critical, late and split are told apart in a picture without color.
- At 390 points width the axis has at least 60 percent of the view (`GNT-075`).

## Assumptions and dependencies

- `critical-path@v1` is frozen and built; the host gives its `SlackRules`.
- The host stores deadlines, constraints and pauses with its tasks.
- The Cargo feature `planning` is on.

## Decisions and alternatives

- **The end is exclusive in the model and inclusive in the text** of a task of days: a task of 2 to 4 March has
  `start` 2 March and `end` 5 March, and reads "2 March to 4 March". A deadline is inclusive in both: it is the last
  day on which the task should be finished.
- **Positions are wall-clock time of the view's zone.** Every day is equally wide, also a day of 23 or 25 hours.
  Durations of timed tasks are elapsed time.
- **The plot engine holds the viewport**: its time axis, its band axis of rows, its wheel and drag and its hit test.
  The view draws the shapes itself, since the engine's scene knows one kind of bar only.
- **Dependency lines are behind the bars**, critical ones above the others.
- **A baseline is older than its plan.** An entry of a task that the plan does not have is ignored and counted, not an
  error. A summary shows what the baseline gives for it. The deviation counts calendar days of the zone. The baseline is
  shown until the user hides it.
- **Constraints and deadlines are facts.** `RKE-102` forbids that a task moves because of them. Alternatives with
  automatic scheduling were left out by the owner.
- **Pauses belong to one task.** Several tasks under a summary would give the same picture, but then progress,
  assignments and dependencies would have to be split too.
- **Groups give another plan for showing.** `Plan::grouped` makes headings of the groups, so that drawing, folding and
  keys need no second way. The plan of the host stays what is changed, and outline numbers and slack come from it.
- **Slack stands as a dotted line with a stop**, as planners know it, for tasks without children only: the room of a
  summary is that of its last part.
- **New texts stand in `GanttDetailMessages`**, beside `Messages`, so that hosts that write out all fields of
  `Messages` do not break.

- **One thing at a time is loud.** The look follows the patterns of Microsoft Project: its usual chart shows bars, links and
  milestones only, and the critical path and the baseline have views of their own (Detail Gantt, Tracking Gantt). Here they
  are switches, and a host that wants a calm start hides both with `set_baseline_shown(false)` and
  `set_critical_shown(false)`, as the gallery does. Taken over are also pale bars with a darker finished part, summary
  tasks as thin brackets in the color of text, thin links with one bend, lines between the rows and the edges in the
  calendar header. Red stays for what is critical, late or broken, and for today.
- **The planned dates are a wide gray bar behind a lower one.** A thin line below the bar looked like a line between two rows
  or a dependency, and where a task moved nothing tied it to its bar. Position in the same row does.
- **Not taken over:** names of people beside the bars, since links would cross them and the tree names the tasks.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| A dependency whose end is inside a folded task: hide it, or draw it to the folded task? | Hide it: the types would mislead. The name of the shown end still names it |
| First day of the week? | That of `Locale` (`RKA-082`), Monday unless the host says otherwise |
| Error codes for a cycle among parents or a bad progress | `dependency_cycle` and `invalid_domain` (`non_finite` for not a number) |
| A native scrollbar? | An own thumb, which a pointer can drag, since the engine's viewport places the rows |
| Route lines around the bars of other tasks? | No; lines bend at the ends of their own bars and run behind others |
| Do pauses change the critical path? | No: the duration of a task is the working time between its dates, pauses included |
| A task in two groups? | Refused, because a row is one task |
| Show nearly critical tasks? | Not marked; their slack is said in words |

## Risks

| Risk | Level | Response |
|---|---|---|
| Red now means critical, late and broken | medium | Forms differ (bar, flag, bracket) and each row says which one it is |
| Planners expect a deadline to move tasks | medium | The summary and the documentation say that nothing moves |
| The critical path of a very large plan is calculated again for each new plan | low | It is linear in tasks and dependencies (`CRP-041`) and off without rules |

## Open points

None.

## Release and rollback

All additions are optional: without rules, details and groups the view is that of v1, except for the narrow tree
(`GNT-075`). `GanttEvent` is `non_exhaustive`, so `CriticalShown` breaks no host. `Look`, which lays out plans outside
the view, has three more fields with a default. Taking it back means removing the calls.
