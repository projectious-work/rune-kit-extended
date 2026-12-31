# calendar-hours: changes from v1 to v2

**Rationale:** Bernhard asked on 2026-12-31 for a calendar close to that of Microsoft Outlook. The menu and the form are in
`appointment-editing`; this version adds what the calendar itself lacked.

**Added requirements:** `CHR-038` (the start as well), `CHR-050` to `CHR-053` (work week, number of the week, time scale, a time by
drag), `CHR-060` to `CHR-063` (small month, categories, search, a date to go to).

**Changed requirements:** `CHR-013`: holds for the work week too. `CHR-024`: the keys 1 to 6 choose the mode, because the work week
stands second.

**Changed through `interfaces.toml` only:** none.

**Retired requirements:** none.

**Files that differ from v1:** `CHANGES.md`, `SPEC.toml`, `design/side.png`, `design/week-phone.png`, `design/week.png`,
`interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`. `design/drag.png` stays with v1.
`FREEZE.sha256` of v1 is not copied.
