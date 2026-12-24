# planning-views: requirements (feature, v1)

Normative, *EARS* style. IDs `PLV-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Resources

- **PLV-001** A `Plan` SHALL hold resources and assignments beside its tasks. A resource has an identity, a name, a
  capacity in whole minutes of each working day (1 to 1,440) and, optionally, a work calendar of its own.
- **PLV-002** An assignment SHALL name a task, a resource and its units (`RKE-063`): either **work**, a number of
  minutes for the whole task (1 to 60,000,000), or a **share** of the capacity in thousandths (1 to 10,000).
- **PLV-003** The elapsed time of a task SHALL NOT be taken for work.
- **PLV-004** An assignment loads the days of its task in the zone of the view: the days of a task of days, or every
  date that the wall-clock time of a timed task touches. A change of the clock SHALL NOT add or remove a day.
- **PLV-005** Of these days, the assignment loads the working days of the resource's calendar, otherwise of the
  calendar of the view (`RKE-064`). If there is none among them, work SHALL be spread over all days of the task and a
  share gives nothing.
- **PLV-006** Work of `M` minutes over `n` days SHALL put `floor((k+1) M 1000 / n) - floor(k M 1000 / n)` thousandths
  of a minute on the `k`-th of them, so that the days add up to `M` exactly. A share of `s` thousandths SHALL put `s`
  times the capacity in minutes, in thousandths of a minute, on each of them.
- **PLV-007** The capacity of a day is that of the resource on a working day and 0 otherwise. A day is over-allocated
  if its load, rounded down to whole minutes, exceeds its capacity. Tasks that only overlap are no conflict
  (`RKE-063`).
- **PLV-008** A week adds the load and capacity of its seven days and is over-allocated if one of them is, even if the
  week as a whole has room.
- **PLV-009** The causes of a day or week are the assignments that load it, each with its task and amount.
- **PLV-010** An assignment to a task without a time or to a milestone loads nothing and SHALL be counted as such for
  its resource. An assignment to a summary task loads the days that the summary spans.

## Resource view

- **PLV-020** The view SHALL show one row for each resource, with its name and capacity, and columns for days or
  weeks. A week starts on the first day of the week of `Locale`, Monday unless the host says otherwise.
- **PLV-021** A cell with load or capacity SHALL show both in hours and minutes and a bar against a line at the
  capacity.
- **PLV-022** An over-allocated cell SHALL differ by a sign, a border and its text, not only by color, and its name SHALL
  say by how much and name the tasks that load it, at most three by title and the rest as a number.
- **PLV-023** For a cell, the view SHALL list the tasks that load it with their amounts, reachable by keyboard, right
  below the rows.
- **PLV-024** Only where the host gives today, the header of the column that holds it SHALL show a dot and the date in
  the accent color and SHALL be named with the date and today. It SHALL NOT use the color or the border of an
  over-allocated cell.

## Calendar view

- **PLV-030** The view SHALL show a month as whole weeks, or one week, of the day under the cursor. Weeks start as in
  `PLV-020`.
- **PLV-031** Every task with a time that is no summary task SHALL be shown from its first to its last day. A task that
  goes on over the end of a week SHALL continue in the next one and say so by a sign at both ends.
- **PLV-032** Bars of one week SHALL NOT overlap. Where a day has more than there is room for, the view SHALL show
  "+N more" for it, with the number of its hidden tasks.
- **PLV-033** For a day, the view SHALL list all its tasks, reachable by keyboard.
- **PLV-034** Non-working days of the host's calendar SHALL be shaded and named so.

## Roadmap view

- **PLV-040** The view SHALL show lanes: one for each top-level summary task with the tasks and milestones without
  children below it, and one for those below none. The host MAY give other lanes. A task that a lane names but the
  plan does not have is left out.
- **PLV-041** Tasks of one lane SHALL be packed into rows so that none overlaps another, each in the first row that is
  free, in the order of their start. A mark takes at least the width it is drawn with.
- **PLV-042** The axis SHALL have the levels month, quarter and year. Changing the level keeps the middle of the shown
  time.
- **PLV-043** A milestone SHALL differ from a task by a sign and by its name.
- **PLV-044** The lines of the units and of today SHALL lie behind the titles of the marks and break at them. The line
  of today SHALL be wider than the others and have a name with its date, which the summary of the view says too.

## All views

- **PLV-050** The views SHALL change no task, resource or assignment. Each completed action of the user SHALL report
  one event, after the state holds the change.
  An action that also moves the cursor or the shown time SHALL report each of these too (`RKA-065`). The views stay
  within the years that a date can name.
- **PLV-051** The current task is the selection. `go_to` SHALL make a task current and show it; the views mark it where
  it is shown. It returns true for every task of the plan: one without an assignment, a time or a lane becomes
  current, but no view has a place to show it.
- **PLV-052** Only where the host gives today, the views SHALL mark it and offer to go there. No view reads a clock
  (`RKA-036`).
- **PLV-053** Each view has one tab stop for its content; its buttons are tab stops of their own. Every action by
  pointer SHALL be possible by keyboard. Moving SHALL announce where the user is (`RKA-045`).
- **PLV-054** What a frame builds SHALL depend on what is visible, not on the number of tasks, resources or days of the
  plan. What depends on all data is computed when the data change.
- **PLV-055** While data are loading, empty or failed, the views SHALL show the preset of `view.patterns`.
- **PLV-056** Every text SHALL come from `Messages`; dates SHALL be replaceable by the host (`RKA-041`). Texts with a
  count SHALL be worded so that they need no plural form.
- **PLV-057** The heights of rows, lines of bars and marks SHALL follow the density and the target size on touch of
  the design layer.
- **PLV-058** Each view SHALL have a story of the catalogue, without handlers (`RKA-052`).

- **PLV-059** The views SHALL accept from the host the identities of tasks that wait for an answer (`RKA-085`). A
  cell, bar or mark with such a task SHALL have a dashed outline in the paint role `pending`, so that it does not
  differ by color only. The names of cells and days SHALL say how many of their tasks are pending; the names of marks
  and of list entries SHALL say that the task is pending. A day does not outline a task that it only counts in
  "+N more".

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the plan of the host may come from anyone. *Tampering:*
resources and assignments are checked whole before they are used, and the views change no data (`PLV-050`). *Denial of
service:* numbers are bounded (`PLV-001`, `PLV-002`), sums use 64 bits, working days are counted without walking over
them and lists are paged; the host limits the number of items of untrusted data. *Information disclosure:* errors name
identities and positions, never names or titles (`RKA-060`). *Spoofing*, *repudiation* and *elevation of privilege* do
not apply.

**Data and class:** tasks, resources (which may be persons) and their load, in memory only; class set by the host.
**Retention and deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
