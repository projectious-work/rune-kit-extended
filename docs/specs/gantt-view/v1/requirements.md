# gantt-view: requirements (feature, v1)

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

## View

- **GNT-020** The view SHALL show the tasks as a tree, depth first in the order of the host, with title, start and end,
  and beside it a calendar axis with one row for each shown task. Both SHALL scroll vertically together.
- **GNT-021** A task SHALL be drawn as a bar, a summary task as a thin bar with a point at each end, a milestone as a
  diamond at its start. The finished part of a bar SHALL be solid and the open part hollow. A task without a time SHALL
  have no mark.
- **GNT-022** A dependency between two shown tasks SHALL be drawn as a line of horizontal and vertical parts from the
  start or end of the first to the start or end of the second that its type names, with an arrow head at the second.
  Lines SHALL be behind the bars. A dependency with a hidden end is not drawn.
- **GNT-023** Where the host gives a work calendar and a day is at least 6 points wide, non-working days SHALL be
  shaded.
- **GNT-024** Only where the host gives today, the view SHALL draw a line in the middle of that day. The view SHALL NOT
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
- **GNT-050** Where a baseline is set and shown, a task that it dates SHALL have a thin bar at the foot of its row,
  below its own, a planned milestone a small diamond there, so that they differ by place and form and not only by
  color. A task that it does not date SHALL have neither.

## Interaction

- **GNT-030** The rows SHALL be one tab stop with the keys of `keys`. The buttons SHALL be tab stops of their own.
- **GNT-031** Every action by pointer SHALL also be possible by keyboard. Dragging the axis pans it; dragging the
  thumb scrolls the rows.
- **GNT-032** Each completed action SHALL report the events of `GanttEvent`: one for each kind of committed state that
  it changed. A drag reports when it ends; a cancelled drag of the thumb goes back and reports nothing.
- **GNT-033** The view SHALL change no task.
- **GNT-051** Only where a baseline is set, the toolbar SHALL have a button that shows and hides it, reported as
  `BaselineShown`. It is shown until the user hides it.

## Assistive technology

- **GNT-040** The rows SHALL be a tree table: one focusable element with a name and a summary, rows with level,
  position in the whole list and, for summary tasks, whether they are open.
- **GNT-041** The name of a row SHALL say the title, the kind, the dates, the progress and the tasks it depends on,
  with type and lag.
- **GNT-042** Moving by keyboard SHALL announce the new current row (`RKA-045`).
- **GNT-043** Task, summary task and milestone SHALL differ by shape and by name, not only by color.
- **GNT-044** Every text SHALL come from `Messages`; dates SHALL be replaceable by the host (`RKA-041`).
- **GNT-052** Where a baseline is shown, the name of a row that it dates SHALL say the name of the baseline, the
  planned dates and the deviation of start and end in days (`GNT-013`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the plan of the host may come from anyone. *Tampering:* a plan
is checked whole before it is used (`GNT-001`, `GNT-007`), and the view changes no task (`GNT-033`). *Denial of
service:* no function recurses on the depth of the data (`GNT-008`) and only the shown part is built (`GNT-027`);
creating a plan reads every task and dependency, so the host limits their number for untrusted data. *Information
disclosure:* errors name identities and positions, never titles (`RKA-060`). *Spoofing*, *repudiation* and *elevation
of privilege* do not apply: the host acts on events in its own process.

**Data and class:** tasks, dates and dependencies of the host, in memory only; class set by the host. Rows and
summaries show them to assistive technology as the view shows them to the eye. **Retention and deletion:** nothing is
stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
