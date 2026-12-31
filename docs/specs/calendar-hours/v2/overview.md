# calendar-hours: overview (feature, v2)

Non-normative. Requirements (`CHR-NNN`) are in `requirements.md`; names and keys in `interfaces.toml`.

## Goal

Users see and move appointments by time in a day or a week (F-75, `RKE-101`).

## Scope and non-goals

1. **Model** (`model.schedule`): appointments, schedules, changes, conflicts, and the lanes of what overlaps. No Rune.
2. **View** (`view.schedule`): `ScheduleView` with the modes day, work week, week and month, and `ScheduleSide` beside it with a
   search, a small month and the categories. Agenda and year are in `recurrence`.

**Non-goals:** the menu and the form of an appointment (`appointment-editing`), sending or reading of calendar files
(`exchange`), automatic planning.

## Success criteria

- A user moves an appointment to another day and time with the pointer, a finger or keys only.
- The gallery's page `appointments` shows a week at 1200 by 800 and three days at 390 points, with nothing cut off.
- 6,000 appointments on one day neither stop the window nor hide that some are missing.

## What is new in v2

Requested by the owner of the project on 2026-12-31: the calendar shall come near to that of Microsoft Outlook. The work week, the
number of the week, the time scale, a new time by drag, the handle at the start, the small month, the categories and the search are
new (`CHR-038`, `CHR-050` to `CHR-053`, `CHR-060` to `CHR-063`). The other requirements hold as in v1, except the keys of `CHR-024`.

## Assumptions and dependencies

- `model.time` gives dates, instants, zones and work calendars.
- The host knows the present time and gives it to the view; the library reads no clock.
- The Cargo feature `scheduling`, which brings `planning`.

## Decisions and alternatives

- **The existing `CalendarView` stays as it is.** It shows tasks of a plan by day (`planning-views`, frozen). It shows no repeated
  appointments; `ScheduleView` does, in every mode.
  `ScheduleView` shows appointments and has its own month, because the two have other data, events and keys.
- **Proposals instead of changes**, as in `kanban-board` and `gantt-editing`: the host stays the owner of the data.
- **A whole week or at most four days.** Part of five or six would take the week apart; a narrow week begins at the day the user goes to.
- **Drawn only as far as in view:** the slots of the hours. All appointments of the days shown are built, up to 5,000.
- **The buttons stand below the grid**, so that nothing moves under the pointer when an appointment is chosen.

| Question | Decision |
|---|---|
| Does a press on an empty slot make an appointment? | The second press on the same slot asks for one. A single press only moves the cursor |
| May appointments overlap? | Yes; the proposal names what overlaps. `BookingView` refuses it |
| Steps of a drag | 15 minutes, counted from the old time, so that 9:10 stays at ten past |

## Risks

| Risk | Level | Response |
|---|---|---|
| A drag by finger competes with scrolling | medium | Only the chosen appointment can be dragged by finger; buttons do the same |
| Many appointments at once are too narrow to read | medium | A least width, and a button with the number of the others |

## Open points

None.

## Release and rollback

Everything is new behind the Cargo feature `scheduling`. It is taken back by a release without it; no stored data depend
on it.
