# core-charts: changes from v1 to v2

**Rationale:** the design review of 2026-12-29 found gray boxes in the legend, tools in a line of their own on a phone, labels on top of bars, and
numbers without groups.

**Added requirements:** `CHT-025`, `CHT-026`.

**Changed requirements:** `CHT-008` (groups and month names), `CHT-021` (the label covers no data, the summary names the marks).

**Changed through `interfaces.toml` only:** `CHT-031` (two more keys of elements).

**Retired requirements:** none.

**Sections:** the sections that the standards require since version 5.0.0 were added; they change no requirement. The open
questions of v1 are now decisions, because v1 was approved with their proposals.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`. New: `summary.md`, `design/phone.png`, `design/desk.png`.
`FREEZE.sha256` of v1 is not copied.
