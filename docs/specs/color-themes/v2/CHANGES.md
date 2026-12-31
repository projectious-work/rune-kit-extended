# color-themes: changes from v1 to v2

**Rationale:** the owner accepted the calmer look of the projectious theme on 2026-12-30 and asked for the same in all themes. There,
cards, tables and fields stand on a color of their own above the ground of the window. In v1 both had the background of the theme, so
only a line set a card off.

**Changed through `interfaces.toml` only:** `CTH-010` and `CTH-012` (`mapping.ground`: the ground of the window is a little darker than
the background of the theme; every other color stays as in v1) and `CTH-011` (texts and marks also reach their contrast on that ground).

**Added requirements:** `CTH-022` (cards stand out from the window).

**Retired requirements:** none.

**Breaking for hosts:** `c.page` of a theme is no longer its background. A host that wants the old look fills its window with
`c.bg_base`.

**Files that differ from v1:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`,
`design/tokyo-night.png` and `design/tokyo-night-before.png`. The sections that the standards require since version 5.0.0 were added; they
change no requirement. `FREEZE.sha256` of v1 is not copied.
