# statistical-charts: changes from v1 to v2

**Rationale:** the design review of 2026-12-29 found values on some bars and not on others. The comparison with the galleries of Matplotlib 3.11.2
(F-124) found bars of a histogram that begin on the axis.

**Added requirements:** `STA-066`, `STA-067`, `STA-068`.

**Changed requirements:** `STA-033` (values in all cells or in none, without a box and in one ink that is easily read, F-128).

**Changed through `interfaces.toml` only:** `STA-061` (two more keys of elements).

**Retired requirements:** none.

**Sections:** the sections that the standards require since version 5.0.0 were added; they change no requirement. The open
questions of v1 are now decisions, because v1 was approved with their proposals.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`. New: `summary.md`, `design/values.png`.
`FREEZE.sha256` of v1 is not copied.
