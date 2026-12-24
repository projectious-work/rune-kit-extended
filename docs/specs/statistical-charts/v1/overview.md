# statistical-charts: overview (feature, v1)

Non-normative. Requirements (`STA-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users read distributions, heatmaps, waterfall and Pareto charts (`RKE-033`, `RKE-034`, `RKE-035`, `RKE-037`).

## Scope

`model.chart` describes five kinds of chart and computes their statistics: histogram, box plot by category, heatmap,
waterfall and Pareto. `view.charts` draws them with the plot engine and the parts of the existing charts, in one
component. Both need the Cargo feature `charts-statistical`.

Not in scope: the density plot that the architecture also names for this feature, export, range selection, a viewport
shared with other charts, stacked or grouped histograms, a second y axis.

## Design notes

- **The model decides every number.** The view only places what the model computed, so tests check statistics without a
  window.
- **One item model.** A bin, group, cell, step or category is one item: the keyboard moves over items, the readout and
  the table show the same texts of an item.
- **Nothing disappears silently.** Missing, not finite and out of range values are counted and said.
- **Color is never the only cue:** cells carry their value or a sign, rises are hollow and falls filled.
- **Pareto without a second axis:** the cumulative sum stands on the value axis, whose top tick labels also give the
  share of the total.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| S1 | Add the density plot? | Yes, in v2, with the bandwidth rule stated like the bin rule |
| S2 | Other quartile methods than linear interpolation? | Later, as an option of the box plot |
| S3 | Histogram heights as density where bins differ in width? | Later, as an option; v1 shows counts and says so |
| S4 | Should a waterfall with a missing change give no totals instead of totals of the known changes? | Keep the known totals and say how many steps are missing |
| S5 | Gather small Pareto categories in one "other" bar? | The host does that |
| S6 | Range selection and a shared viewport (`RKE-035`)? | With linked statistical views, in v2 |
| S7 | Zoom a heatmap along both axes? | v1 zooms along x only |
