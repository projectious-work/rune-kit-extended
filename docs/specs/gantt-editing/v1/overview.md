# gantt-editing: overview (feature, v1)

Non-normative. Requirements (`GED-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users move, resize and link tasks by pointer or keyboard, and the application decides about each change
(`RKE-040`, `RKE-014` to `RKE-016`).

## Scope

`model.plan` gets the changes of a plan, their inverse and their checks. `view.planning` adds editing to `GanttView`
of `gantt-view`: moving, changing start, end and progress, creating and deleting dependencies, pending and rejected
changes.

Not in scope: creating, deleting, renaming or reparenting tasks; moving summary tasks; changing the type or lag of a
dependency that exists (delete and create it); rescheduling of other tasks; several tasks at once; scrolling the axis
while a drag is at its edge; resources (F-19); the critical path (F-31).

## Design notes

- **One action, one proposal.** The view keeps a preview while the user acts and the proposal until the host answers;
  the plan stays the host's (`RKA-016`). `PlanChange::inverse` and `Plan::applied` are what a host needs to undo.
- **Grips are on the current task only**, outside its bar, so that the whole bar moves it however narrow it is. The
  progress grip is inside and therefore only on a wide bar.
- **A mode for keys.** A letter starts an action, arrows change the preview, Enter proposes, Escape cancels. The same
  mode has buttons, so that no action needs a drag (WCAG 2.2, 2.5.7).

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| E1 | What does "the unit of the zoom level" snap to? | Days for tasks of days at every level; timed tasks to hours at Day and to days else. Page keys move by one column of the level |
| E2 | What does a lock protect? | Dates and progress of the task, and dependencies that end at it |
| E3 | A dependency between a summary task and its own part? | Allowed, as `gantt-view` allows it |
| E4 | May an item with an open proposal be changed again? | No, until the host answers |
| E5 | Should the view list the dependencies it would contradict to the user? | No; only the proposal carries them |
