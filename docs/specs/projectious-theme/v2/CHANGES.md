# projectious-theme: changes from v1 to v2

**Rationale:** the features up to version 1.0 bring token groups of their own. Each group needs a decision whether this theme gives it values
or lets it derive them (`PTH-008`).

**Changed through `interfaces.toml` only:** `PTH-008` (the new groups; each derives its values from the theme's `Kit` until the theme publishes
its colour steps).

**Changed:** `PTH-016`. The bars of tasks take the first series color instead of the accent, because the accent of the brand is an
orange red that could hardly be told from the red of critical tasks and of too much work.

**Changed:** `PTH-005`. The surfaces of the `Kit` are put into the order that the components of this library expect. Before, cards had no
surface of their own, and headers and totals were the brightest places of a table (design review of 2026-12-30).

**Added requirements:** `PTH-017` (the order of the surfaces) and `PTH-018` (selections and bars in tables are blue, not in the red accent).

**Retired requirements:** none.

**Files that differ from v1:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `fixtures/contrast.toml` (the pairs of the new groups), the text of
`requirements.md` and `summary.md`, and the titles of `journeys.md` and `overview.md`. `FREEZE.sha256` of v1 is not copied.
