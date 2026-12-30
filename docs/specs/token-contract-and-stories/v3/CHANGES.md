# token-contract-and-stories: changes from v2 to v3

**Rationale:** the design review before v1.0 found that totals and titles of groups looked like selected rows. Their ground was as
strong as that of a selection.

**Added requirements:** none.

**Changed requirements:** none.

**Retired requirements:** none.

**Catalog:** the derivation of `GridTokens::total_bg` changed from `c.layer_02` to `c.layer_01`. Its contrast does not change: the text on it
still needs 4.5 to 1.

Bernhard found the lines of all charts too thin (F-128). `ChartTokens` got the widths of all lines of a drawing: new are `guide_width`,
`axis_width`, `outline_width`, `strong_width` and `area_share`; `line_width` changed from 1.5 to 2.25, `marker_size` from 6 to 7, and the
derivation of `axis` from `c.icon_faint` to `c.text_muted`. The pattern is TikZ: a line is as strong as the stem of the letters beside it,
and data are clearly stronger. `GraphTokens` got
`edge_width` and `edge_strong` for the same reason. `ArrowTip` gives the head of an arrow for the width of its line.

**Also:** the basis is `rune-kit-extended-architecture@v7`. The groups of tokens that came with later features stay in the specifications of
those features.

**Files that differ from v2:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `overview.md`, `summary.md`, and the titles of `journeys.md` and
`requirements.md`. New: `design/totals.png`, `design/totals-before.png`. Removed: `design/core-charts.png`,
`design/core-charts-before.png`, `design/series.png`, `design/series-before.png`. `FREEZE.sha256` of v2 is not copied.
