# data-grid: changes from v2 to v3

**Rationale:** eight additions of the roadmap join the grid: rows below rows, details, conditions, saved views, actions on many
rows, entry into blocks, formats and charts from cells. Each has its own specification; this version names what the grid itself gets.

**Added requirements:** `DGR-010`, `DGR-044` to `DGR-048`, `DGR-051`. The last four come from the design review before v1.0: values, missing rows and
totals are easier to read, and a table fills its place. Hosts that compare drawn text see other words and signs than before.

**Changed requirements:** `DGR-009` (an arrangement that `data-grid@v2` stored is read).

**Changed through `interfaces.toml` only:** `DGR-004` (the condition also has to hold, and two opposite filters), `DGR-007` (circles of
rows), `DGR-032` and `DGR-040` (new events beside the old ones), `DGR-042` (several rows with boxes).

**Changed token:** `GridTokens.total_bg` derives from `c.layer_01`, as `token-contract-and-stories@v3` says.

**Retired requirements:** none.

**Files that differ from v2:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`. New: `design/task-list.png`. Removed: `design/semicolons.txt`. `FREEZE.sha256` of v2 is not copied.
