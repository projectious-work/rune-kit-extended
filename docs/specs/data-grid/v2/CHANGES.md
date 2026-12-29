# data-grid: changes from v1 to v2

**Rationale:** the security test for v0.2.0 found two gaps. A formula inside a text ran when a spreadsheet read the file with
semicolons, and one cell with a text from others could stop the window.

**Added requirements:** `DGR-024`, `DGR-043`.

**Changed requirements:** none.

**Changed through `interfaces.toml` only:** none; `[export]` and `[data_grid]` describe the two additions.

**Retired requirements:** none.

**Sections:** the sections that the standards require since version 5.0.0 were added; they change no requirement. The open questions
of v1 are now decisions, because v1 was approved with their proposals.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`. New: `summary.md`,
`design/semicolons.txt`. `FREEZE.sha256` of v1 is not copied.
