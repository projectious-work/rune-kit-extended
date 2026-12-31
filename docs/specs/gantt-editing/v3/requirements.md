# gantt-editing: requirements (feature, v3)

Normative, *EARS* style. IDs `GED-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Model

- **GED-001** A change of a plan SHALL name the item, its old value and its new value: the time of a task, its
  progress, or a dependency that is created or deleted (`RKA-016`).
- **GED-002** The inverse of a change SHALL exchange old and new. Applying a change SHALL give a new plan that passed
  all checks of `gantt-view`, or a typed error; the old plan stays.
- **GED-003** Moving a timed task SHALL keep its elapsed duration and move its start by wall-clock time of the view's
  zone. A task of days SHALL keep its number of days. The pauses of a moved task SHALL keep their distance to its start.
- **GED-004** Changing the start or end SHALL keep the other one, and the task SHALL last at least one step
  (`GED-012`), or its old duration if that is shorter. Pauses SHALL stay where they are, with at least one step of work
  before the first and behind the last, or as much as there was.
- **GED-005** A proposal SHALL carry, beside its change (`PlanProposal.contradicts`), the dependencies that the new
  values contradict, as a fact. Nothing SHALL be rescheduled.
- **GED-050** The pauses of a task, together with its time, its deadline and its constraint SHALL each be a change
  (`GED-001`) with old and new value, or none for a deadline or a constraint that is not there.
- **GED-051** Splitting a task SHALL put a pause into its work and move what follows by the length of the pause; joining
  SHALL take a pause out and move what follows back. The amount of work SHALL stay. A split beside a pause that exists
  SHALL make that one longer.
- **GED-057** A proposal SHALL carry the changed task and the summary tasks above it whose deadline is missed or whose
  constraint is broken with the new values (`PlanProposal.breaks`), and the preview SHALL say those of the task. No task
  SHALL move because of it (`RKE-102`).

- **GED-070** The title of a task, its place in the tree, a new task and the deletion of a task SHALL each be a change
  (`GED-001`). A place SHALL name the task above and the next task beside it, or none of them. A task SHALL move with its
  parts.
- **GED-071** For a task the plan SHALL give the places one step up, down, deeper and higher, or none where there is no
  such place.
- **GED-072** The deletion of a task SHALL name all that goes with it: its parts, and the dependencies and assignments
  of all of them. Its inverse SHALL bring all of it back to the same places.
- **GED-073** A new task whose identity exists already, a place within the task itself and a place below a task that is
  not there SHALL be typed errors; the old plan stays. A next task that is not there any more SHALL count as none.
- **GED-074** A proposal of a new place or a new task SHALL name what it contradicts and breaks as `GED-005` and `GED-057` say.
- **GED-075** A change of the tree made while others change the plan too SHALL be adapted so that taking it back does not
  undo the changes of the others.

## What can be changed

- **GED-010** Editing SHALL be off unless the host turns it on.
- **GED-011** The host SHALL be able to lock tasks. A locked task SHALL keep its time and progress, and no dependency
  that ends at it SHALL be created or deleted. A summary task SHALL not be moved, resized or given progress; a
  milestone SHALL only be moved. A task without a time SHALL NOT be moved or resized; it can get progress and
  dependencies. An action that is not possible SHALL say why.
- **GED-012** Times SHALL change in steps: a day for a task of days; an hour at the zoom level Day and a day at the
  others for a timed task. Progress SHALL change in steps of 5 %.
- **GED-056** Splitting, joining, deadline and constraint SHALL be off unless the host turns them on beside editing. While
  they are off, their keys SHALL do nothing and their buttons SHALL not be there.
- **GED-054** A summary task, a locked or pending task, a group of the view (`GNT-073`), a task without the date that an
  action needs, a task too short to be split, a task with as many pauses as it may have (`GNT-074`) and a task without a
  pause to join SHALL keep their details, and the view SHALL say why.

- **GED-084** Creating, renaming, deleting and arranging tasks SHALL be off unless the host turns them on beside
  editing. While they are off, their keys, drags and buttons SHALL do nothing or not be there. While the view shows tasks by
  groups (`GNT-073`), tasks SHALL be neither created nor arranged, and the view SHALL say why.
- **GED-083** A locked or pending task SHALL also keep its title and its place, and neither it nor a task with such a part
  SHALL be deleted; the view SHALL say why.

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
- **GED-052** The deadline action SHALL start at the deadline, or else at the last day of the task, and SHALL move it by
  days and clear it.
- **GED-053** The constraint action SHALL start at the constraint, or else at "start no earlier" with the first day of the
  task, and SHALL go through the six kinds and none, move the date by days and clear it. Until the user chooses a
  date, changing between start and finish SHALL take that day of the task.
- **GED-055** Applying a deadline or a constraint that equals the old one SHALL end the action and propose nothing.
- **GED-058** A new plan that changes the time, the pauses, the deadline or the constraint that a preview started from
  SHALL clear the preview (`GED-022`).
- **GED-059** The split action SHALL start in the middle of the work, but behind one step of it, with a pause of one step, a day or for a timed task
  an hour, and SHALL move the place and change the length by such steps. The join action SHALL go through the pauses.

- **GED-076** A new task SHALL stand right below the current one, or as the last one without a current task, begin when
  that one ends and last one column of the zoom level; a milestone has no length. The user SHALL write its title in its
  row. Until the host answers, the row SHALL be shown as pending.
- **GED-077** Escape or an empty title SHALL create nothing and make the task from before current again. If the host
  rejects the new task, its row SHALL go and the message SHALL name its title. If a new plan has the identity of the task whose title is
  being written, the title SHALL stay and the task SHALL get another identity.
- **GED-078** The title of a task SHALL change in its row, by a key, a button or two presses. Enter, a press elsewhere in
  the view and another action SHALL propose what was written; an empty or unchanged title SHALL propose nothing. The
  title SHALL have at most 500 letters.
- **GED-079** Deleting SHALL propose at once, say how many parts go too and make the next task current that stays.
- **GED-080** The keys and buttons that arrange a task SHALL move it by one place and propose at once; where there is no such
  place, the view SHALL say so. A folded task that gets a part SHALL open.
- **GED-081** A drag of a row SHALL arrange its task: a line shows the place between two rows and its depth, an edge
  around a row says that the task becomes a part of that one, and the title goes with the pointer. Rows out of sight SHALL
  come into view when the pointer is above or below the rows.
- **GED-082** A drop on a place that is not possible or no change, Escape and a cancelled drag SHALL propose nothing.
- **GED-085** On touch a finger SHALL scroll the rows, except on the current one, which it moves.
- **GED-060** Without a current task the view SHALL say in place of the buttons that one must be chosen. With one it SHALL
  offer to move it, to change its progress and to link it, and the other actions in a menu that shows their keys; where
  tasks can be created (`GED-084`), also a new task, the last also without a current task, and renaming. During
  an action it SHALL offer the steps, applying and cancelling, and only applying SHALL stand out. None of this SHALL move
  the plan in a view that is not narrow.
- **GED-061** In a view narrower than the breakpoint `small` of the `Design` these buttons SHALL stand below the plan.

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
- **GED-043** The keys SHALL be those of `keys`, and where tasks can be created, those of `keys_of_the_tree`. Where editing is off, they SHALL do nothing.

## Quality

- **Functional suitability (correctness):** 100 % of the tested splits keep the amount of work, and joining restores the
  task (`GED-051`).
- **Interaction capability (accessibility):** 100 % of the actions work without a drag and without a pointer (`GED-020`,
  `GED-052`, `GED-053`, `GED-059`, `GED-076` to `GED-080`).
- **Reliability (recoverability):** the inverse of each change restores the plan (`GED-002`, `GED-050`, `GED-072`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the plan of the host may come from anyone. *Tampering:* the view
only proposes (`GED-023`), and applying checks the whole plan (`GED-002`). *Repudiation:* the host records what it
accepted; the view keeps no history. *Elevation of privilege:* `editable` and locks are a matter of the interface and
no authorization; the host SHALL authorize each proposal (`RKE-014`). *Denial of service:* a preview and a frame cost
what is shown; the cycle check reads each dependency once per action. *Information disclosure:* messages show titles
that the view shows already, and the reason of the host as given; errors name identities only (`RKA-060`). *Spoofing*
does not apply: the host acts on events in its own process.

**Data and class:** tasks, dates, pauses, dependencies and reasons of the host, in memory only; class set by the host.
**Retention and deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
