# appointment-editing: overview (feature, v2)

Non-normative. Requirements (`APE-NNN`) are in `requirements.md`; names and keys in `interfaces.toml`.

## Goal

Users add, change, copy and delete appointments in the calendar itself, close to what they know from Microsoft Outlook (F-75).

## Scope and non-goals

1. **Model** (`model.schedule`): place, guests, answer, reminder, private and how the time is shown; edits for one date, for the
   following ones or for all; the steps between two schedules; the reminders that are due. No Rune.
2. **View** (`view.schedule`): the menu of an appointment and of a free time, the question which dates are meant, and the form.

**Non-goals:** sending invitations, showing reminders by itself, several categories for one appointment, files at an appointment,
several calendars over each other, automatic planning.

## Success criteria

- A user changes every field of an appointment with the mouse, with keys only, and with a finger.
- The gallery's page `appointments` does all of it, with undo.

## Assumptions and dependencies

- `calendar-hours@v2` shows the calendar; `recurrence` has the rules and the field for them.
- The Cargo feature `scheduling`.

## Decisions and alternatives

- **Edits instead of proposals.** A drag stays a proposal with a number (`CHR-030`). The menu and the form report an edit; the host
  takes it over with one call or refuses it. Nothing waits, so nothing is marked as waiting.
- **The question comes before the form**, as in Outlook, because the time and the rule in the form depend on the answer.
- **One date with other contents becomes an appointment of its own.** A date with only another time stays an exception of the rule.
- **The host gives the layer.** Menus and forms must stand over the whole window; without a layer the calendar works as before.
- **The library sends nothing and wakes nobody.** The host knows the mail, the clock and the notices of the system.
- **A text that takes too long is shown in part and cannot be changed there.** It comes from others, and a field with a part of it
  would lose the rest when it is saved.

| Question | Decision |
|---|---|
| Does a press beside the form close it? | No; typed words must not be lost |
| What does the form show for "this and following" from a moved date on? | The usual time of the rule, because it is for all that follow |
| Does the calendar undo? | The host does, because it owns the data; `steps_to` gives the steps |

## Risks

| Risk | Level | Response |
|---|---|---|
| New identities collide when several people edit | medium | The host sets how they begin (`set_new_ids`) |
| Users take "private" for protection | medium | The requirement says that it is a mark; the host filters |

## Open points

None.

## Release and rollback

Everything is behind the Cargo feature `scheduling` and the call `build_in`. It is taken back by a release without it; no stored data
depend on it.
