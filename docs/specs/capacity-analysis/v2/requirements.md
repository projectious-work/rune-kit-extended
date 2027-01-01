# capacity-analysis: requirements (feature, v2)

Normative, *EARS* style. IDs `CPA-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Working hours

- **CPA-001** A `WorkCalendar` MAY state, for days of the week, one or more intervals of work within the day, and for
  single dates exceptions with intervals or none. Times are whole minutes of wall-clock time of the plan's zone; an
  interval ends at most at the midnight that ends its day.
- **CPA-002** Intervals of one day that are empty, end after midnight, or overlap or touch each other SHALL be refused
  with `invalid_interval`, and so SHALL stated hours without any interval. A shift over midnight is one interval on each of its two days.
- **CPA-003** An exception SHALL win over weekday and holiday: none is a day off, any interval makes the date a
  working day. Hours that are stated for a day of the week on which the calendar
  does not work SHALL have no effect.
- **CPA-004** A calendar without stated hours and exceptions SHALL behave as before; a working day without stated hours
  is worked for the whole day.
- **CPA-005** The library SHALL give the capacity of a date in minutes, the working minutes between two instants and
  the instant after or before an amount of working time. Work that fills an interval ends at its end.
- **CPA-006** A change of the clock SHALL add and remove no working time. A wall-clock result that the clock skips
  gives the instant after the gap, one that occurs twice the earlier one, never one on the wrong side of the start.
  Between the two passes of a repeated hour the working time is 0.

## Critical path

- **CPA-010** Where the calendar of `critical-path` states hours, the duration, lag and slack of timed tasks SHALL
  count only the time within them.
- **CPA-011** A task of days SHALL keep its number of working days and start and end at midnight; between two tasks of
  days a lag of 24 hours SHALL be one working day. A plan of tasks of days only SHALL have the same times with and
  without hours.

## Analysis

- **CPA-020** The analysis SHALL give, for each resource and each group of the host, capacity, load, utilization and
  over-allocation of any range of days, and in particular of days, weeks (from the first day of `Locale`) and months.
- **CPA-021** The load SHALL be that of `planning-views@v3` (`PLV-004` to `PLV-006`, `PLV-010`), with the same work
  calendar.
- **CPA-022** The capacity of a day SHALL be 0 on a day off; otherwise the minutes that the resource's calendar (or
  that of the rules) states for the date, else the minutes per day of the resource, times the percent of the
  allocation that holds on that date (100 without one).
- **CPA-023** An allocation SHALL be 0 to 1,000 percent over a period from its first day up to and without
  `to` that is not empty; periods of one resource SHALL
  not overlap. A higher percent SHALL be refused with `invalid_units`, an empty or overlapping period with
  `invalid_interval`, and a resource that the plan does not have with `unknown_id`. A group that occurs twice, or a member
  twice in it, SHALL be refused with `duplicate_id`, an unknown member with `unknown_id`.
- **CPA-024** A resource is over-allocated on a day if its load, rounded down to whole minutes, exceeds its capacity. A
  range, and a group, is over-allocated if one of its days and members is, whatever their sums; the excess SHALL not be
  reduced by room elsewhere.
- **CPA-025** The causes of a range SHALL be the assignments that load it with task and amount; the causes of its
  over-allocation those on the over-allocated days only.
- **CPA-026** The capacity, load and excess of days SHALL add up to those of weeks and months, and those of the members
  to those of a group.
- **CPA-027** The analysis SHALL count for each assignment all days from the first to the last of its task, days off
  included. More than 2,000,000 of them together SHALL be refused with `limit_exceeded` and the name
  `capacity_load_days`.

## View

- **CPA-030** The view SHALL show one row for each group and resource and one column for each day, week or month, with
  the utilization in words above a bar. The track of the bar SHALL be the capacity and equally long in every cell; a load
  beyond it SHALL go on after its end, as far as there is room.
- **CPA-031** An over-allocated cell SHALL differ by a sign, text and a second part of its bar, not only by color, and SHALL say so where
  the sum of its period fits. Its name SHALL give load, capacity, excess and at most three causing tasks.
- **CPA-032** By button and key the user SHALL reach the next and previous over-allocated period of a resource, in the
  order of time and then of rows; where there is none, the button is off.
- **CPA-033** A selected period SHALL show its figures, its over-allocated days and its tasks. Each selection SHALL
  report one event; a gesture that selects what is selected reports none. A scroll that a selection causes is reported
  too (`RKA-065`).
- **CPA-034** The view SHALL offer the shown periods of the row of the cursor as a table, and a text summary with the
  number of over-allocated days.
- **CPA-035** The view SHALL change no data of the host itself (`CPA-058`), read no clock, take every text from `Messages`, show the presets of
  `view.patterns` for data that are loading, empty or failed, and have a story.
- **CPA-036** What a frame builds SHALL depend on what is visible; what depends on all data is computed when they
  change.

## Changing work

- **CPA-050** Where the host turns it on, the user SHALL be able to drag the work of a cell of a resource to other periods and
  into the row of another resource. A press on such a cell SHALL also make its task current, as `PLV-073` says; the cells
  of a group stay for reading, because its members carry the work.
- **CPA-051** A drag into another row SHALL give the assignment to that resource and keep its days and amount (`PLV-074`).
- **CPA-052** All of this SHALL be possible by keys and by buttons without a drag, also the start and the end of a task (`PLV-075`).
- **CPA-053** The user SHALL be able to change the amount, add a resource and end its work, as `PLV-076` says. While something is
  being changed, all utilizations, signs and sums SHALL be those of the change, and the work that moves SHALL have dashed boxes.
- **CPA-054** What cannot change SHALL stay as it is, and the view SHALL say why (`PLV-077`).
- **CPA-055** Changing work SHALL be off unless the host turns it on; while it is off, the keys, drags and buttons of this section
  SHALL not be there.
- **CPA-056** The days SHALL change in steps of 1 and 7 by keys and buttons, in columns of a month of 7 and 28. In columns of a week or a
  month a drag SHALL count days, by the part of a column that the pointer went.
- **CPA-057** Touch, narrow views and the menu of the buttons that have no room follow `PLV-080`.
- **CPA-058** Each completed change SHALL report exactly one `WorkProposal` to `on_proposal`, as `PLV-081` says. Until the host
  answers, the cells of its task SHALL have a dashed outline in the paint role `pending` (`RKA-085`).

## Quality

- **Functional suitability (correctness):** days add up to weeks and months, and members to groups, with a difference of 0
  thousandths of a minute (`CPA-026`).
- **Performance efficiency (capacity):** up to 2,000,000 days of assignments are analysed; more are refused (`CPA-027`).
- **Interaction capability (accessibility):** 100 % of the over-allocated periods can be reached by key and by button
  (`CPA-032`).

## Security and data

The plan, calendars, allocations and groups may come from anyone. *Tampering:* they are checked whole before use and
the view only proposes changes, which the host checks and authorizes (`CPA-058`, `RKE-014`). *Denial of service:* intervals are bounded by the day, percent and load days are bounded
(`CPA-023`, `CPA-027`), times outside the calendar give `overflow`, causes are paged; the host limits the number of
holidays, exceptions, allocations and groups of untrusted data. *Information disclosure:* errors carry identities and
positions, never names or titles. Data (resources may be persons; their load and leave) stay in memory; their class is
set by the host. Nothing is stored or sent. No secrets, authentication or cryptography.
