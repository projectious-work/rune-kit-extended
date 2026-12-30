# design-layer: changes from v4 to v5

**Rationale:** the owner accepted the calmer look of the gallery on 2026-12-30 and asked for it in all themes. Until now the gallery
made that look itself, so an application did not get it. Now the neutral layer has its headings, distances and edges, and one call
gives the rest.

**Added requirements:** `DSL-020` (headings that differ clearly) and `DSL-021` (`Design::look`).

**Changed requirements:** none.

**Changed through `interfaces.toml` only:** `DSL-001` and `DSL-002` (the neutral values of the headings, of `space.panel`, `space.page`
and `state.control_edge`).

**Retired requirements:** none.

**Breaking for hosts:** without a layer of their own, titles of panels and charts grow from 13 to 15 points, the distance inside panels,
menus and notices from 8 to 16. A host that wants the old look sets `space.panel`, `space.page` and the headings itself.

**Files that differ from v4:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`,
`requirements.md`, `summary.md`, the new pictures `design/text.png` and `design/text-before.png`, and the picture that is gone,
`design/panel-header.png`. `FREEZE.sha256` of v4 is not copied.
