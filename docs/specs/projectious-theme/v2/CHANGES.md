# projectious-theme: changes from v1 to v2

**Rationale:** the features up to version 1.0 bring token groups of their own. Each group needs a decision whether this theme gives it values
or lets it derive them (`PTH-008`). Since its release v0.3.0 the theme
publishes its color scales with twelve steps and follows the text size of the system. Its release v1.0.0-rc.2 gives `c.text_accent`
the color of its links, so that selected rows and marks are blue, and publishes the accent as text apart from it.

**Changed through `interfaces.toml` only:** `PTH-008` (the new groups; each derives its values from the theme's `Kit`), `PTH-006` (text
sizes grow with the text size of the system) and `PTH-007` (ordered values, as in heat maps, run from step 3 to step 11 of the brand's
primary color instead of ending in the first series color).

**Changed:** `PTH-016`. The bars of tasks take the first series color instead of the accent, because the accent of the brand is an
orange red that could hardly be told from the red of critical tasks and of too much work.

**Changed:** `PTH-005`. The surfaces of the `Kit` are put into the order that the components of this library expect. Before, cards had no
surface of their own, and headers and totals were the brightest places of a table (design review of 2026-12-30).

**Added requirements:** `PTH-017` (the order of the surfaces) and `PTH-018` (selections and bars in tables are blue, not in the red accent).

**Retired requirements:** none.

**Files that differ from v1:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `fixtures/contrast.toml` (the pairs of the new groups), the text of
`requirements.md` and `summary.md`, and the titles of `journeys.md` and `overview.md`. `FREEZE.sha256` of v1 is not copied.
