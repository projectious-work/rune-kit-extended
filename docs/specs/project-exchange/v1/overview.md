# project-exchange: overview (feature, v1)

Non-normative. Requirements (`MPX-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users bring a plan from or to Microsoft Project; the host reads and writes the file (F-98).

## Scope and non-goals

**Model** (`model.exchange`): `read_project`, `write_project`. Cargo feature `exchange`. Pure functions over text.

**Non-goals:** the closed format `.mpp`, costs, notes, own fields, rules for dates, recurring tasks as such, several
projects in one file, files of other planning programs.

## Success criteria

- A plan of this library is the same after it was written, read by MPXJ, written by MPXJ and read again.
- A file of 50,000 tasks is read within five seconds in a release build.

## Assumptions and dependencies

- The published XML schema of Project (`http://schemas.microsoft.com/project`).
- `roxmltree` reads XML. It is pure Rust, has no document types with external parts, and is under `MIT OR Apache-2.0`.

## Decisions and alternatives

- **Manually scheduled tasks.** Otherwise Project calculates all dates again by its own rules.
- **Losses are data**, with a kind, a number and the first tasks, so that the host can say it in its own language.
- **A guard before the reader.** It counts depth, attributes and namespaces in one pass, because the reader needs quadratic
  time for some hostile texts.
- **A working day of a delay becomes a whole day.** Plans here have delays in minutes of the clock. This is named as a loss.

## Risks

| Risk | Level | Response |
|---|---|---|
| Project reads a detail in another way than MPXJ | medium | Trial with Project before v1.0; the elements follow the schema in its order |
| Files of unusual calendars | low | What does not fit is named (`MPX-003`) |

## Open points

None.

## Release and rollback

All items are additive. A release without the feature takes it back; no stored data depend on it.
