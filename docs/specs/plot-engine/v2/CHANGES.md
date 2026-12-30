# plot-engine: changes from v1 to v2

**Rationale:** the design review of 2026-12-29 found that a time axis wrote whole ISO dates, so that a phone had room for one label, and that
large numbers had no groups.

**Added requirements:** `PLE-006`, `PLE-007`, `PLE-008`.

**Changed requirements:** none in this document; the three take the place of a part of `RTR-009` and of the default texts of
`tick_label` of `rendering-trial@v2`.

**Changed through `interfaces.toml` only:** none; `[time_ticks]` and `[time_labels]` describe the additions.

**Retired requirements:** none.

**Sections:** the sections that the standards require since version 5.0.0 were added; they change no requirement. The open
questions of v1 are now decisions, because v1 was approved with their proposals.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`. New: `summary.md`, `design/times.png`.
`FREEZE.sha256` of v1 is not copied.
