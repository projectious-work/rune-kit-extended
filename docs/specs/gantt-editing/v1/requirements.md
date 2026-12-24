# gantt-editing: requirements (feature, v1)

Normative, *EARS* style. IDs `GED-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Model

- **GED-001** A change of a plan SHALL name the item, its old value and its new value: the time of a task, its
  progress, or a dependency that is created or deleted (`RKA-016`).
- **GED-002** The inverse of a change SHALL exchange old and new. Applying a change SHALL give a new plan that passed
  all checks of `gantt-view`, or a typed error; the old plan stays.
- **GED-003** Moving a timed task SHALL keep its elapsed duration and move its start by wall-clock time of the view's
  zone. A task of days SHALL keep its number of days.
- **GED-004** Changing the start or end SHALL keep the other one, and the task SHALL last at least one step
  (`GED-012`), or its old duration if that is shorter.
- **GED-005** A proposal SHALL carry, beside its change (`PlanProposal.contradicts`), the dependencies that the new
  values contradict, as a fact. Nothing SHALL be rescheduled.

## What can be changed

- **GED-010** Editing SHALL be off unless the host turns it on.
- **GED-011** The host SHALL be able to lock tasks. A locked task SHALL keep its time and progress, and no dependency
  that ends at it SHALL be created or deleted. A summary task SHALL not be moved, resized or given progress; a
  milestone SHALL only be moved. A task without a time SHALL NOT be moved or resized; it can get progress and
  dependencies. An action that is not possible SHALL say why.
- **GED-012** Times SHALL change in steps: a day for a task of days; an hour at the zoom level Day and a day at the
  others for a timed task. Progress SHALL change in steps of 5 %.

## Actions and proposals

- **GED-020** The user SHALL be able to move a task, change its start, end or progress and create and delete a
  dependency of each of the four types, by pointer and by keyboard (`RKE-016`). Each SHALL also be possible by
  pointer without dragging.
- **GED-021** While the user acts, the view SHALL show a preview and say its new values. Each step by keys SHALL be
  announced.
- **GED-022** Escape, the Cancel button, a cancelled gesture or a new plan that changes the edited value or removes
  the item SHALL clear the preview and propose nothing (`RKA-017`). A new plan without the task of an open proposal
  SHALL drop that proposal without a message.
- **GED-023** A completed action that changes something SHALL report exactly one `Proposed` with a `PlanProposal`; one
  that changes nothing SHALL report none. The view SHALL change no task and no dependency.
- **GED-024** A dependency that would close a cycle, also with open proposals, that joins a task with itself or that
  exists already, with the same tasks and the same type, SHALL be refused with a message and not proposed. The message of a cycle SHALL name its tasks.

## Answers of the host

- **GED-030** Until the host answers, the tasks of a proposal SHALL be shown and named as pending (`RKA-085`), and no
  other change of them SHALL be possible.
- **GED-031** Accepting a proposal SHALL end its pending state. The view draws the host's plan only (`RKA-016`).
- **GED-032** Rejecting a proposal SHALL end its pending state and show the host's reason with the task, in an element
  that assistive technology announces at once, until the user dismisses it or starts another action. A second
  rejection replaces the first message.
- **GED-033** An answer to a proposal that is not open SHALL return `Stale` and change nothing.

## Pointer and keys

- **GED-040** On the current task the view SHALL show grips for start and end outside its bar, handles for new
  dependencies beyond them and, where the bar is at least four grips wide, one for progress. Every grip and the part
  that moves SHALL be at least 24 by 24 points, and a touch target on touch (WCAG 2.2, 2.5.8). No grip SHALL cover the
  part that moves of a bar narrower than three grips.
- **GED-041** A dependency SHALL be drawn from the handle to the start or end of a task; the two ends give its type.
  A press on a dependency line SHALL offer to delete it.
- **GED-042** Nested in a scrolling page, a drag that edits SHALL not scroll the page, also by touch.
- **GED-043** The keys SHALL be those of `keys`. Where editing is off, they SHALL do nothing.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the plan of the host may come from anyone. *Tampering:* the view
only proposes (`GED-023`), and applying checks the whole plan (`GED-002`). *Repudiation:* the host records what it
accepted; the view keeps no history. *Elevation of privilege:* `editable` and locks are a matter of the interface and
no authorization; the host SHALL authorize each proposal (`RKE-014`). *Denial of service:* a preview and a frame cost
what is shown; the cycle check reads each dependency once per action. *Information disclosure:* messages show titles
that the view shows already, and the reason of the host as given; errors name identities only (`RKA-060`). *Spoofing*
does not apply: the host acts on events in its own process.

**Data and class:** tasks, dates, dependencies and reasons of the host, in memory only; class set by the host.
**Retention and deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
