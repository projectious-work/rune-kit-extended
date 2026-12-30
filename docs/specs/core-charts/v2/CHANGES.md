# core-charts: changes from v1 to v2

**Rationale:** the design review of 2026-12-29 found gray boxes in the legend, tools in a line of their own on a phone, labels on top of bars, and
numbers without groups. The comparison with the galleries of Matplotlib 3.11.2 (F-124) found lines that begin on the axis,
axis titles far from their axis, and three left edges in one chart.

**Added requirements:** `CHT-025`, `CHT-026`, `CHT-027`, `CHT-028`.

**Changed requirements:** `CHT-008` (groups and month names), `CHT-020` (bars differ by their fill and not by a sign on each, F-128), `CHT-021` (the label covers no data, the summary names the marks),
`CHT-023` (axis titles stand near their labels).

**Changed through `interfaces.toml` only:** `CHT-004` (`headroom`: room beside the data), `CHT-031` (two more keys of elements).

**Retired requirements:** none.

**Sections:** the sections that the standards require since version 5.0.0 were added; they change no requirement. The open
questions of v1 are now decisions, because v1 was approved with their proposals.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`. New: `summary.md`, `design/phone.png`, `design/desk.png`.
`FREEZE.sha256` of v1 is not copied.
