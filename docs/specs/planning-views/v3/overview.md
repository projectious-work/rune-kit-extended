# planning-views: overview (feature, v3)

Non-normative. Requirements (`PLV-NNN`) are in `requirements.md`; names in `interfaces.toml`; changes from v2 in `CHANGES.md`.

## Goal

Users move tasks where they see them: on the roadmap to other days and into other lanes, in the calendar to other days
(`RKE-041`, `RKE-014` to `RKE-016`). In the resource view they give work to other people and
change its days and amount.

## Scope and non-goals

Three views over the same `Plan` as the Gantt view: `ResourceView` shows resources against their capacity, `CalendarView` a month or
a week of days, `RoadmapView` lanes on a coarse axis. Users move tasks and their ends in the calendar and on the
roadmap; this version lets them change who works when and how much in the resource view. The three share the selection by task identity.

**Non-goals:** changing resources and their capacity; two people changing one assignment at the same time (`co-editing`); creating, renaming and deleting tasks here (`gantt-editing@v3` has
it); hours within a day; dragging over the edge of the shown month; scrolling to rows out of sight during a drag; rescheduling.

## Success criteria

- On the pages `roadmap` and `calendar` of the gallery a planner moves a task with keys only, with buttons only and by dragging,
  and takes it back.
- On the page `resources` a planner gives work to someone else and changes its amount in the same three ways.
- Each action gives exactly one proposal.

## Assumptions and dependencies

- `gantt-editing@v3` has the changes of a plan and the proposal; the views use the same.
- The host sets the plan that it accepted in every view that shows it.

## Decisions and alternatives

- **The same proposal as in the Gantt chart.** A host answers all views with the same code; only the state that it answers
  differs.
- **One shared base for both views** (preview, proposals, keys, buttons), so that they behave alike.
- **Another lane keeps the days.** A drag that changed both would need two changes, and one of them is often a slip of the hand.
- **Work has a proposal of its own,** `WorkProposal` through `on_proposal`. The published events and `PlanChange` stay as they
  are, so no host has to change.
- **Another person keeps the days,** for the same reason as another lane.
- **A new person starts with all of their capacity.** The amount is one step away, and the preview says when it is too much.
- **The end of work is not asked twice.** The host can undo it.
- **Lanes of the host stay.** The view does not know what they mean.
- **V moves in the calendar**, because M and W choose month and week there; on the roadmap it is M, as in the Gantt chart.
- **The box of the preview is dashed and opaque**, and the old mark pale, so that both are told apart without color.
- **Steps grow with the level.** At the level year a day is less than a point wide.

Deviations from the architecture, unchanged since v1: the views place Rune elements themselves and take only the input of the wheel from
the plot engine (`RKA-034`).

## Risks

| Risk | Level | Response |
|---|---|---|
| A task is moved by a slip of the hand | medium | A drag needs four points, the host can take it back or lock tasks, and on touch only the chosen task moves |
| The events are no longer `Eq` | low | Named in the changes; `PartialEq` stays |
| A hidden bar of a full day cannot be dragged | low | The list of the day makes it current, and keys and buttons move it |

## Open points

None.

## Release and rollback

Moving is off until a host calls `editable(true)`, for each view on its own. Taking it back means removing the call; the plan stays as it is.
