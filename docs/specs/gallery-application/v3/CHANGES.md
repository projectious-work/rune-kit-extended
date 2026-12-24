# gallery-application: changes from v2 to v3

**Rationale:** the gallery shows components that were built after v2 was frozen. This version states what it shows.

1. New pages `diagrams` (group "Data and documents"), `delivery` (group "Charts"), and `board` and `network` (group
   "Planning"). The last two fill the window.
2. The page `forms` has the examples `number`, `tags`, `transfer`, `tree` and `files` below the order form.
3. The page `diagrams` has the examples `flowchart`, `sequence`, `source` and `graph`; `delivery` has `burn-down`,
   `burn-up`, `flow`, `cycle-time` and `throughput`.
4. The test entry lists the keys of the new parts.
5. GAL-050 names its four pages, because the group "Planning" now has pages that show other data.

**Added requirements:** `GAL-061`, `GAL-062`.

**Changed requirements:** `GAL-046`, `GAL-049`, `GAL-050`.

**Changed through `interfaces.toml` only:** `GAL-002`, `GAL-009`, `GAL-059`.

**Retired requirements:** none.

**Files that differ from v2:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`.
`FREEZE.sha256` of v2 is not copied.
