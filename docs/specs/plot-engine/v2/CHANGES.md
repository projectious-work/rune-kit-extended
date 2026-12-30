# plot-engine: changes from v1 to v2

**Rationale:** the design review of 2026-12-29 found that a time axis wrote whole ISO dates, so that a phone had room for one label, and that
large numbers had no groups. The comparison with the galleries of Matplotlib 3.11.2 (F-124) found labels moved away from their ticks,
ticks without marks, and different distances at the two axes. Bernhard found lines too thin, dashes that wander while a chart is moved, and
boxes behind labels (F-128); the pattern for widths and labels is TikZ with PGFPlots.

**Added requirements:** `PLE-006`, `PLE-007`, `PLE-008`, `PLE-046`, `PLE-047`, `PLE-048`, `PLE-049`.

**Changed requirements:** `PLE-045` (no marks between categories). `PLE-006` to `PLE-008` take the place of a part of `RTR-009` and of the default texts of
`tick_label` of `rendering-trial@v2`, and `PLE-048` that of the widths and patterns there.

**Changed through `interfaces.toml` only:** `PLE-041` (`[label_room]` has room on the right and at the top, and more below);
`[time_ticks]`, `[time_labels]` and `[tick_mark]` describe the additions, `[stroke]` and `[pattern]` too. `PLE-044`: the share of an area is a fifth.

**Retired requirements:** none.

**Sections:** the sections that the standards require since version 5.0.0 were added; they change no requirement. The open
questions of v1 are now decisions, because v1 was approved with their proposals.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`. New: `summary.md`, `design/times.png`.
`FREEZE.sha256` of v1 is not copied.
