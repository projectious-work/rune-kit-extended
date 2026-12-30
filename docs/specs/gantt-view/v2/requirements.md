# gantt-view: requirements (feature, v2)

Normative, *EARS* style. IDs `GNT-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Model

- **GNT-001** A `Plan` SHALL hold tasks and dependencies. Creating it SHALL return the first error of `errors`, in
  their order.
- **GNT-002** A task SHALL have an identity, a title, an optional parent, a progress from 0 to 1 and either calendar
  days, instants or no time. Its end SHALL be excluded from it (`RKA-035`).
- **GNT-003** A milestone SHALL end where it starts. Another task with a time SHALL end after its start.
- **GNT-004** A task with children is a summary task. It SHALL span from the earliest start to the latest end of its
  descendants; its own time and milestone mark SHALL be ignored.
- **GNT-005** The progress of a summary task SHALL be the mean of the progress of the tasks without children below it,
  weighted by their duration. If all of them have no duration, it SHALL be their plain mean. The duration of a task of
  days is 24 hours for each day; that of a timed task is the elapsed time.
- **GNT-006** Dependencies SHALL be of the four types of `RKE-062`, each with a lag in whole minutes of at most 3,650
  days in either direction.
- **GNT-007** A cycle among parents or among dependencies SHALL be reported with the identities of the tasks in it
  (`RKE-042`).
- **GNT-008** No function of the plan SHALL recurse on the depth that the host's data give.
- **GNT-009** The host SHALL name the time zone of the view. A day starts at midnight there. An instant SHALL be placed
  by its date and time of day in that zone.
- **GNT-010** A work calendar SHALL say for each date whether it is a working day, from the working weekdays and the
  holidays that the host gives (`RKE-064`).
- **GNT-011** A `Baseline` SHALL hold a name and planned dates by task identity, apart from the plan. Creating it
  SHALL report, in this order, more than 100,000 entries, a task dated twice and dates that end before they start, or
  at it without being a milestone.
- **GNT-012** An entry of a task that the plan does not have SHALL be ignored, and the baseline SHALL tell how many
  there are.
- **GNT-013** The deviation of a task SHALL be the calendar days by which its first and its last day are after the
  planned ones, negative where earlier, in the time zone of the view.
- **GNT-014** No change of the plan, dragging or accepted edit SHALL change a baseline (`RKE-038`).
- **GNT-070** The outline number of a task SHALL be its place among the parts of each task above it, in the order of the
  host, such as `2.1.3`. Of a task more than 12 levels deep it SHALL tell the last 12.
- **GNT-072** A task MAY have a deadline and one constraint. A deadline is the last day on which the task should end; the
  model SHALL tell by how many days it is missed. A constraint SHALL have one of the six kinds of `constraint` and a
  date, and the model SHALL tell whether the dates of the task keep it. Neither SHALL move a task (`RKE-102`).
- **GNT-074** A task that is no milestone MAY have at most 100 pauses, in order, told in days or instants as its time is.
  Creating a plan SHALL refuse pauses that overlap, touch each other or leave no work before the first or behind the last.
  A pause SHALL not count for the weight of the progress (`GNT-005`), and the days that it takes as a whole SHALL not
  count for the load of a resource. The pauses of a summary task SHALL be ignored.

## View

- **GNT-020** The view SHALL show the tasks as a tree, depth first in the order of the host, with title, start and end,
  and beside it a calendar axis with one row for each shown task. Both SHALL scroll vertically together.
- **GNT-021** A task SHALL be drawn as a bar, a summary task as a thin bar with a point at each end, a milestone as a
  diamond at its start. The finished part of a bar SHALL have the full color and the open part a pale one, that of a
  task inside an edge of the full color. A task without a time SHALL have no mark.
- **GNT-022** A dependency between two shown tasks SHALL be drawn as a line of horizontal and vertical parts from the
  start or end of the first to the start or end of the second that its type names, with an arrow head at the second.
  From an end to the start of a later task it SHALL have at most one bend and reach the bar from above or below, just behind its
  start, or in the middle of a bar too short for that. Lines SHALL be behind the bars. A dependency with a hidden end is not drawn.
- **GNT-023** Where the host gives a work calendar and a day is at least 6 points wide, non-working days SHALL be
  shaded.
- **GNT-024** Only where the host gives today, the view SHALL draw a line in the middle of that day, behind the bars. The view SHALL NOT
  read a clock (`RKA-036`).
- **GNT-025** The axis SHALL have the zoom levels day, week, month and quarter, with two rows of labels of calendar
  units. Changing the level SHALL keep the middle of the shown time.
- **GNT-026** Going to a task SHALL unfold its ancestors, make it current and bring its row and the start of its mark
  into the shown part.
- **GNT-027** The view SHALL build only the rows and marks near the shown part, whatever the number of tasks
  (`RKA-049`).
- **GNT-028** Items that the host marks as pending SHALL have an outline in the pending color and say so in their name
  (`RKA-085`).
- **GNT-029** While data are loading, empty or failed, the view SHALL show the preset of `view.patterns`.
- **GNT-050** Where a baseline is set and shown, a task that it dates SHALL have a gray bar behind its own, a planned milestone a gray diamond. It SHALL reach beyond the bar above and below, so
  that the two differ by size and not only by color; all bars are lower meanwhile. A task that it does not date SHALL have
  neither. The open part of a summary bar SHALL have an edge there, because it is as gray. A legend SHALL name the baseline
  beside the same gray.
- **GNT-060** Only where the host gives `SlackRules`, the view SHALL show the critical path of the plan
  (`critical-path@v1`).
- **GNT-063** A new plan of the host SHALL change the critical path at once.
- **GNT-064** Where the critical path of a plan cannot be calculated, the view SHALL say so in the place of its marks
  and give the error to the host.
- **GNT-065** Critical tasks and dependencies SHALL be drawn in the critical color, the tasks also with a thicker edge, the
  dependencies also wider and above the others. The tree SHALL NOT mark them again; their names say it (`GNT-061`). A task without children that is not critical and has slack SHALL have a dotted line from its end to
  the latest time at which it must be finished, with a stop there.
- **GNT-073** The host SHALL be able to show the tasks without children under groups of its own instead of their
  parents, in the order of the groups; tasks of no group follow. Groups that share an identity with a task or each other
  or that share a task SHALL be refused, and nothing changes. The plan of the host, its outline numbers and its critical
  path SHALL stay, and the groups SHALL stay for new plans that they fit. Without the groups the tree SHALL be folded as
  it was before.
- **GNT-075** In a view narrower than the breakpoint `small` of the `Design` the tree SHALL take at most 40 percent of
  the width, but at least 120 points.
- **GNT-078** A thin line SHALL separate the rows, through the tree and the axis. The two rows of calendar units SHALL have
  edges where their units begin, in line with those of the axis, and the axis SHALL begin right below them.
- **GNT-077** The zoom levels SHALL be segments of one control. The other tools SHALL stand beside them as far as they
  have room, and the rest in a menu. In a view narrower than the breakpoint `small` all of them SHALL stand in the menu,
  so that one line of controls is above the plan.
- **GNT-076** A deadline SHALL be a flag at the end of its day, a constraint a bracket at its date that is open to the
  allowed side; one that is not kept SHALL be drawn in the critical color. A task with pauses SHALL be a bar for each
  part, joined by dotted lines, and its finished part SHALL fill the parts from the first one on.

## Interaction

- **GNT-030** The rows SHALL be one tab stop with the keys of `keys`. The buttons SHALL be tab stops of their own.
- **GNT-031** Every action by pointer SHALL also be possible by keyboard. Dragging the axis pans it; dragging the
  thumb scrolls the rows.
- **GNT-032** Each completed action SHALL report the events of `GanttEvent`: one for each kind of committed state that
  it changed. A drag reports when it ends; a cancelled drag of the thumb goes back and reports nothing.
- **GNT-033** The view SHALL change no task.
- **GNT-051** Only where a baseline is set, the toolbar SHALL have a switch that shows and hides it, reported as
  `BaselineShown`. It is shown until the user hides it.
- **GNT-062** Where `GNT-060` holds, the toolbar SHALL have a switch that hides and shows the critical path, reported as
  `CriticalShown`. The choice SHALL stay when the host gives other rules.

## Assistive technology

- **GNT-040** The rows SHALL be a tree table: one focusable element with a name and a summary, rows with level,
  position in the whole list and, for summary tasks, whether they are open.
- **GNT-041** The name of a row SHALL say the title, the kind, the dates, the progress and the tasks it depends on,
  with type and lag.
- **GNT-042** Moving by keyboard SHALL announce the new current row (`RKA-045`).
- **GNT-043** Task, summary task and milestone SHALL differ by shape and by name, not only by color.
- **GNT-044** Every text SHALL come from `Messages`; dates SHALL be replaceable by the host (`RKA-041`) and
  otherwise be written as in the other views, such as `2 Mar 2026`.
- **GNT-052** Where a baseline is shown, the name of a row that it dates SHALL say the name of the baseline, the
  planned dates and the deviation of start and end in days (`GNT-013`).
- **GNT-061** While the critical path is shown, the name of a row SHALL say that the task is critical or how much slack it
  has (`CRP-051`), and the summary of the view SHALL say how many tasks are critical.
- **GNT-071** The name of a row SHALL say its outline number where the host shows them, its deadline with the days by
  which it is missed, its constraint and whether it is kept, and into how many parts its pauses split it.

## Quality

- **Interaction capability (accessibility):** 100 % of what the axis marks as critical, late, broken or split is also in
  the name of its row (`GNT-061`, `GNT-071`).
- **Interaction capability (operability):** at 390 points width the axis takes at least 60 % of the view (`GNT-075`).
- **Performance efficiency (resource use):** 10,000 tasks build no more rows than the shown part needs (`GNT-027`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the plan of the host may come from anyone. *Tampering:* a plan
is checked whole before it is used (`GNT-001`, `GNT-007`), and the view changes no task (`GNT-033`). *Denial of
service:* no function recurses on the depth of the data (`GNT-008`) and only the shown part is built (`GNT-027`);
creating a plan reads every task and dependency, so the host limits their number for untrusted data; a task has at
most 100 pauses (`GNT-074`) and an outline number at most 12 levels (`GNT-070`). *Information
disclosure:* errors name identities and positions, never titles (`RKA-060`). *Spoofing*, *repudiation* and *elevation
of privilege* do not apply: the host acts on events in its own process.

**Data and class:** tasks, dates, dependencies and groups of the host, in memory only; class set by the host. Rows and
summaries show them to assistive technology as the view shows them to the eye. **Retention and deletion:** nothing is
stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
