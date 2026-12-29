# dashboard-layouts: changes from v1 to v2

**Rationale:** the owner decided on 2026-12-25 to add maximizing (F-60). v1 left it out as open question S4.

**Added requirements:** `DSH-030`, `DSH-031`, `DSH-032`, `DSH-033`, `DSH-034`, `DSH-035`, `DSH-036`, `DSH-037`.

**Changed requirements:** none.

**Changed through `interfaces.toml` only:** `DSH-014` (six more texts of `Messages`).

**Retired requirements:** none.

**Catalog:** `DashboardState::maximized`, `DashboardState::maximize`, `DashboardEvent::MaximizedChanged`, the keys `maximize` and
`show_all`. The basis is `rune-kit-extended-architecture@v5`.

**Sections:** the sections that the standards require since version 5.0.0 were added; they change no requirement.

**Files that differ from v1:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`, `design/all-panels.png`, `design/maximized.png`. `FREEZE.sha256` of v1 is not copied.
