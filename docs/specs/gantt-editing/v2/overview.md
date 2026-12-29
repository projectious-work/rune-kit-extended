# gantt-editing: overview (feature, v2)

Non-normative. Requirements (`GED-NNN`) are in `requirements.md`; names in `interfaces.toml`; changes from v1 in `CHANGES.md`.

## Goal

Users move, resize and link tasks by pointer or keyboard, split and join them and set deadlines and constraints, and the
application decides about each change (`RKE-040`, `RKE-102`, `RKE-014` to `RKE-016`).

## Scope and non-goals

`model.plan` has the changes of a plan, their inverse and their checks. `view.planning` adds editing to `GanttView`
of `gantt-view@v2`: moving, changing start, end and progress, creating and deleting dependencies, pauses, deadline and
constraint, pending and rejected changes.

**Non-goals:** creating, deleting, renaming or reparenting tasks; moving summary tasks; changing the type or lag of a
dependency that exists (delete and create it); rescheduling of other tasks; several tasks at once; dragging a pause, a
deadline or a constraint; scrolling the axis while a drag is at its edge; resources.

## Success criteria

- On the page `planning` of the gallery a planner splits a task and sets its deadline with keys only and with buttons only.
- Each of the four new actions gives exactly one proposal whose inverse restores the plan.

## Assumptions and dependencies

- `gantt-view@v2` has the details in the model and draws them.
- The host stores pauses, deadline and constraint before it turns the details on.

## Decisions and alternatives

- **One action, one proposal.** The view keeps a preview while the user acts and the proposal until the host answers;
  the plan stays the host's (`RKA-016`). `PlanChange::inverse` and `Plan::applied` are what a host needs to undo.
- **Grips are on the current task only**, outside its bar, so that the whole bar moves it however narrow it is. The
  progress grip is inside and therefore only on a wide bar.
- **A mode for keys.** A letter starts an action, arrows change the preview, Enter proposes, Escape cancels. The same
  mode has buttons, so that no action needs a drag (WCAG 2.2, 2.5.7).
- **The details are a switch of their own.** A host that upgrades keeps the actions it can store.
- **A split keeps the work and moves the end.** Keeping the end would silently shorten the work. The other tasks stay; the
  proposal names the contradicted dependencies.
- **`PlanChange::Pauses` carries time and pauses together**, before and after, because a split changes both and a part of
  it would be invalid.
- **No drag for the details.** Flag and bracket are too small a target beside the grips of the bar.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| What does "the unit of the zoom level" snap to? | Days for tasks of days at every level; timed tasks to hours at Day and to days else. Page keys move by one column of the level |
| What does a lock protect? | Dates, progress and details of the task, and dependencies that end at it |
| A dependency between a summary task and its own part? | Allowed, as `gantt-view` allows it |
| May an item with an open proposal be changed again? | No, until the host answers |
| Should the view list the dependencies it would contradict to the user? | No; only the proposal carries them. Broken deadlines and constraints are said, because they belong to the changed task |
| Deadline of a summary task? | Refused like its other values; the host can set it in the plan |

## Risks

| Risk | Level | Response |
|---|---|---|
| A host turns the details on and does not store a change | medium | The documentation of `details` names the three changes; an answer is needed for each proposal |
| `PlanChange` is no open list, so a `match` on it breaks | medium | Stated in the summary; v1.0.0 has not been released |
| Up and Down mean different things for a split and a constraint | low | The buttons name them, and each step is announced |

## Open points

None.

## Release and rollback

The three variants of `PlanChange` break an exhaustive `match`. A host adds arms for them. Without `details(true)` they
never arrive. Taking it back means removing the switch; stored pauses, deadlines and constraints stay in the plan.
