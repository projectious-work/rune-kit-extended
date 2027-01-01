# appointment-editing: requirements (feature, v2)

Normative, *EARS* style. IDs `APE-NNN` are unique in this slug and never reused. Names and keys are in
`interfaces.toml`, which prevails for them. The requirements on the menu and the form hold where the host builds the calendar with
a layer (`build_in`).

## Menu

- **APE-001** A press with the second button of the mouse, a long press of a finger, the menu key and the button "More actions"
  SHALL open the menu of an appointment and choose it.
- **APE-002** The menu SHALL set how an appointment takes up its time, its category, its reminder and whether it is private, and
  SHALL mark the values that hold. A choice of the value that holds SHALL change nothing.
- **APE-003** While editing is off, and for an appointment that is locked or waits for an answer, the menu SHALL offer only to
  open, to copy, to duplicate where editing is on, and the entries of the host. If it is
  locked while its form is open, then the form SHALL not be saved and SHALL say why.
- **APE-004** When a change or the form concerns an appointment that repeats, the view SHALL first ask whether it is for this date,
  for this and the following dates, or for all. Cancel SHALL change nothing. A date that becomes an appointment of its own SHALL
  stay chosen.
- **APE-005** The keys Delete and Backspace and the menu SHALL delete an appointment; one that repeats SHALL be deleted for the
  dates that the user names.
- **APE-006** The menu of a free time SHALL offer a new appointment there, one for the whole day and one that repeats, to paste
  what was copied, to go to today and to a date, and the modes and time scales.
- **APE-007** The user SHALL copy, cut, paste and duplicate appointments by the menu and by `keys.calendar`. A pasted one SHALL keep
  its length and its other contents, and SHALL get an identity of its own.
- **APE-008** The host SHALL be able to add entries to the menu of an appointment; a choice SHALL be reported as `Chosen`.
- **APE-009** Each edit SHALL be reported as one `Edited`, and the view SHALL show what the host's schedule holds. If the host
  refuses an edit with a reason, then the view SHALL show the reason until the user closes it. A refused form SHALL open again with
  the reason and all that the user typed, unless its appointment is gone or a later change was reported meanwhile.

## Edits of the schedule

- **APE-010** An edit SHALL give a new schedule and leave the old one unchanged. If it names an appointment or a date that the
  schedule does not have, then it SHALL be refused.
- **APE-011** An edit for one date of an appointment that repeats SHALL change only this date.
- **APE-012** An edit for a date and the following ones SHALL end the old rule before that date and begin a new appointment there.
  Another time SHALL then hold for that date too, also where it had a time of its own. An appointment that is left without a date
  SHALL go.
- **APE-013** An edit for all dates SHALL keep the dates that were moved or left out, unless the rule changes; with another first
  date, those that the rule still gives.
- **APE-014** When an appointment that repeats gets another first date, its rule SHALL fit that date.
- **APE-015** Two new appointments SHALL never get the same identity.
- **APE-016** The steps from one schedule to another SHALL give that schedule when they are applied in their order.

## Form

- **APE-020** The form SHALL change title, place, time, whole days, repetition, how the time is shown, reminder, category, private,
  guests and notes. It SHALL keep all that the user did not change, also the seconds of the times, spaces at the ends of
  texts and names with commas. Without a change it SHALL
  report nothing.
- **APE-021** When the start changes, the end SHALL keep its distance. When the user turns whole days off, the form SHALL begin at
  09:00. An end at midnight SHALL count as the end of the day before.
- **APE-022** For an appointment that repeats, the form SHALL use the time zone of the rule and SHALL name it where it is not that
  of the view.
- **APE-023** If a date or time is missing, the end is before the start, or the rule does not fit the date, then the form SHALL stay
  open and say so.
- **APE-024** The form SHALL set and change the rule, except for a single date of an appointment that repeats.
- **APE-025** The form SHALL take the guests as names with commas between them, once each, and SHALL keep the answers of those who
  were there before.
- **APE-026** If the appointment of an open form or menu goes from the schedule, then the form or menu SHALL close, and the view
  SHALL say that it changed.
- **APE-027** A press beside the form SHALL not close it. Escape and Cancel SHALL close it without an edit.
- **APE-028** When others change the appointment while its form is open, the form SHALL change only what the user changed. The time
  and the repetition count as one.
- **APE-029** WHERE a text of the appointment takes too long to show, the form SHALL show its beginning only, SHALL say so and SHALL
  not let the user change it. The text itself SHALL stay as it is. A change that makes the texts of the form take too long SHALL be
  taken back.

## Reminders and invitations

- **APE-030** The schedule SHALL name the reminders that are due between two instants. The library SHALL not show them by itself. How
  early one reminder is SHALL not make the others take longer.
- **APE-031** Where an appointment is an invitation, the menu SHALL offer to accept it, to accept it perhaps and to decline it. The
  library SHALL send nothing.

## Accessibility and texts

- **APE-040** Place, how the time is shown, an answer and private SHALL be part of the name of an appointment, and SHALL be shown by
  words, lines or signs and not by color alone.
- **APE-041** Every text SHALL come from `ScheduleMessages`, `InputMessages` or `Messages`, and every color and distance from
  tokens.

## Quality

- **Functional suitability (correctness):** 100 % of the fields that the user did not change keep their value (`APE-020`, `APE-028`).
- **Reliability (faultlessness):** 0 edits that are applied in part: each one gives a whole schedule or is refused (`APE-010`).
- **Interaction capability (accessibility):** 100 % of the menu and the form can be used by keyboard (`APE-001`, `APE-007`).

## Security and data

The component holds the host's schedule in memory, changes none of it, and opens no file or network connection. Titles, places,
guests and notes are untrusted text: they are shown as text and never read as markup, addresses or commands. "Private" is a mark for
the readers of the host; it hides nothing by itself.
