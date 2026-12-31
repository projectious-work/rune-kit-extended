# calendar-hours: requirements (feature, v2)

Normative, *EARS* style. IDs `CHR-NNN` are unique in this slug and never reused. Names and keys are in
`interfaces.toml`, which prevails for them. Unless a requirement names a mode, it holds for day, work week, week and
month.

## Appointments

- **CHR-001** If two appointments have the same identity, or one ends before it starts, then the schedule SHALL be refused
  with the reason and the schedule shown before SHALL stay.
- **CHR-002** An appointment SHALL last from one instant to another or for whole days. It SHALL be found on every day into
  which it reaches, in the time zone of the view.
- **CHR-003** When an appointment moves, it SHALL keep its length; one of whole days SHALL keep to whole days, and one with
  times SHALL keep its time of day when the clocks change between the old and the new day.

## What is shown

- **CHR-010** In a day and in a week, an appointment SHALL stand at its time and be as high as it is long, at least one line
  of text. Appointments at the same time SHALL stand beside each other without covering each other.
- **CHR-011** When a day or a week opens, it SHALL begin with the hours of work, or at 08:00 without them. When the view was
  away and comes back, it SHALL stand where the user left it.
- **CHR-012** An appointment over midnight SHALL stand on both days. One that lasts whole days, or 24 hours and longer, SHALL
  stand above the hours.
- **CHR-013** Where the width has no room for all its days, a week or work week SHALL show as many days as have room, at most four, and the
  buttons SHALL go on by as many days.
- **CHR-014** Where more appointments are at one time than have room, a button SHALL say how many more there are and SHALL
  open the day.
- **CHR-015** Where the host gives the present time, a line SHALL show it on its day, and today SHALL be marked by more than
  color.
- **CHR-016** The view SHALL show every time in the zone that the host sets, and beside it in a second zone if the host sets
  one. Another zone SHALL not change when an appointment takes place.
- **CHR-017** A month SHALL show the titles that have room and the number of the others. Where a day has no room for titles,
  it SHALL show dots, and the list of the chosen day SHALL stand below.
- **CHR-018** If more than `limits.found` appointments take place in the days shown, then the view SHALL show so many and
  SHALL say that some are missing.
- **CHR-019** The cursor SHALL stop at the first and at the last date of the calendar.

- **CHR-050** The work week SHALL show the days from the first to the last working day of the calendar of work, or Monday to
  Friday without one. The cursor SHALL leave out the other days.
- **CHR-051** Where a view by hours shows more than one day and is at least 480 points wide, it SHALL say the number of the
  week by ISO 8601.
- **CHR-052** The user SHALL choose the minutes between two lines of the hours from `limits.scales`. Each slot SHALL keep room
  for one line of text, and the view SHALL stay at the same time of day.

## Looking and choosing

- **CHR-020** The keys of `keys.calendar` SHALL move the cursor by day and by slot, page, go to today, and go to the next and
  to the previous appointment. The view SHALL say each new place to a screen reader.
- **CHR-021** When the user presses Enter on a free slot, or presses a slot at which the cursor stands, the view SHALL report
  `Requested` with the time of the slot, if it may be edited.
- **CHR-022** A press on an appointment SHALL choose it and report `Selected`; a press on the chosen one SHALL report
  `Activated`. Each press SHALL report one of them.
- **CHR-023** A press on the name of a day SHALL open the day.
- **CHR-024** The user SHALL change the mode by buttons and by the keys 1 to 6.

## Changing

- **CHR-030** While editing is on, a drag SHALL move an appointment by days and by steps of `limits.step_minutes`. When it
  ends elsewhere, the view SHALL report one `Proposed`. The appointment SHALL stay where it was and be marked as waiting until
  the host accepts or refuses the proposal by its number; a refusal SHALL show its reason.
- **CHR-031** A drag at the end of the chosen appointment SHALL change its length, not below one step.
- **CHR-032** A finger SHALL drag only the chosen appointment; elsewhere it SHALL scroll.
- **CHR-033** The keys of `keys.change` and the buttons below the view SHALL do all that a drag does. The new time SHALL be
  shown and said at each step.
- **CHR-034** When the user presses Escape, or the system ends a drag, the change SHALL end without a proposal.
- **CHR-035** If the host has locked an appointment, or it waits for an answer, then it SHALL not be changed, and the view
  SHALL say why.
- **CHR-036** While a change is under way and in its proposal, the view SHALL name the appointments that use one of the same
  resources at the new time.
- **CHR-037** If the host gives a schedule in which the held appointment has changed or is gone, then the change SHALL end
  with a message; otherwise it SHALL go on.

- **CHR-038** A drag at the start of the chosen appointment, the key S and a button SHALL change its start and keep its end.
- **CHR-053** While editing is on, a drag with a mouse over free slots of one day SHALL show the time between them, and its end
  SHALL ask for an appointment at this time. With touch controls a drag SHALL scroll.

## Beside the calendar

- **CHR-060** `ScheduleSide` SHALL show a small month in which the days shown are marked, up to `limits.marked_days`. A press on
  a day SHALL go there in the same mode, and two buttons SHALL show other months.
- **CHR-061** Where the host names categories, a box for each SHALL show or hide its appointments in every mode.
  An appointment that is hidden, also by the search, SHALL not stay chosen.
- **CHR-062** While the search holds words, every mode SHALL show only the appointments whose title, place, note or guests have
  them, without regard to case. Enter SHALL choose the next match within `limits.search_days`; without one the view SHALL say so.
  A match on a day that the work week leaves out SHALL be shown in the week.
- **CHR-063** With Ctrl+G, or Cmd+G, or from the menu of `appointment-editing`, the user SHALL enter a date to go to.

## Accessibility and texts

- **CHR-040** The grid SHALL be one stop of the Tab key. Each appointment SHALL have a name with title, days, times and its
  marks; each slot SHALL have a name with its day, its time and whether it lies outside the hours of work.
- **CHR-041** Marks SHALL differ by lines or signs and not by color alone. With touch controls, every button SHALL be at least
  44 by 44 points.
- **CHR-042** Every text SHALL come from `ScheduleMessages` or `Messages`, every date and time from the formats of the host,
  every color and distance from tokens.

## Quality

- **Performance efficiency (capacity):** 6,000 appointments of one day are cut to 5,000 and said (`CHR-018`).
- **Reliability (faultlessness):** 0 panics with generated appointments at the ends of the calendar, with empty, very long
  and mixed-direction titles.
- **Interaction capability (accessibility):** 100 % of the changes can be made by keyboard (`CHR-033`).

## Security and data

The component holds the host's schedule in memory, changes none of it, reads no clock, and opens no file or network
connection. Titles and notes are untrusted text: they are shown as text and never read as markup or commands.
