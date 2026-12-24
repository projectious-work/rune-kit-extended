# gantt-view: overview (feature, v1)

Non-normative. Requirements (`GNT-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users read a task tree with milestones, progress and dependencies on a calendar axis (`RKE-038`, `RKE-039`,
`RKE-062`).

## Scope

`model.plan` describes tasks and dependencies, checks them, computes what the summary tasks span and lays the bars
out. `view.planning` adds `GanttView`: a tree at the left, the calendar axis at the right, one vertical scroll position
for both. `model.time` gets time zones, work calendars and calendar ticks.

Not in scope: moving, resizing and linking tasks (F-18), resources (F-19), the critical path (F-31), baselines,
editing, export, serialization of the view state, decorations of the host (the extension point `Decoration` of the
architecture, `RKA-067`, `RKE-061`, does not exist yet). The view reads only.

## Design notes

- **The end is exclusive in the model and inclusive in the text** of a task of days: a task of 2 to 4 March has
  `start` 2 March and `end` 5 March, and reads "2 March to 4 March".
- **Positions are wall-clock time of the view's zone.** Every day is equally wide, also a day of 23 or 25 hours.
  Durations of timed tasks are elapsed time.
- **The plot engine holds the viewport**: its time axis, its band axis of rows, its wheel and drag and its hit test.
  Because of that, F-18 gets the engine's interval proposals. The view draws the shapes itself, since the engine's
  scene knows one kind of bar only.
- **Dependency lines are behind the bars**, so that a line never strikes through a bar.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| G1 | A dependency whose end is inside a folded task: hide it, or draw it to the folded task? | Hide it: the types would mislead. The name of the shown end still names it |
| G2 | First day of the week? `Locale` of `RKA-082` does not exist yet | Monday, until `Locale` comes |
| G3 | The architecture has no error code of its own for a cycle among parents or a bad progress | Use `dependency_cycle` and `invalid_domain` (`non_finite` for not a number) |
| G4 | A native scrollbar? The rows are placed by the engine's viewport, not by a scroll view | An own thumb, which a pointer can drag |
| G5 | Route lines around the bars of other tasks? | No; lines bend at the ends of their own bars and run behind others |
| G6 | Check whether dates contradict the dependencies? | No; that belongs to F-18 and F-31 |
