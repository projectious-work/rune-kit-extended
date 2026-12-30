# spreadsheet-charts: overview (feature, v1)

Non-normative. Requirements (`SPR-NNN`) are in `requirements.md`; names and limits in `interfaces.toml`.

## Goal

Whatever flat chart a person knows from a spreadsheet can be drawn here too (roadmap F-149).

## Scope and non-goals

1. **Core charts:** bars to the left, two axes, stacked lines, two marks with one of them stacked, lines with signs or without
   corners, and curved trends.
2. **Prices:** high, low and close without an opening, with or without volumes.
3. **Special charts:** pies, rings, pies with their small parts beside them, radars and contours as lines, smooth curves
   through points.
4. **Chart builder:** every kind of the table below can be chosen by the user (`chart-builder@v1`).

**Non-goals:** charts with depth. Columns, bars, lines, areas and pies in three dimensions, cylinders, cones, pyramids and
surfaces seen from the side are left out by decision of the owner, because depth covers values and changes their size.

## Comparison with Excel

The kinds are those of Microsoft's page on the chart types in Office and of the list `XlChartType`, read on 2026-12-30.

| In Excel | Here | New |
|---|---|---|
| Clustered, stacked and 100 % columns | Bars upward; groups, values, shares | |
| Clustered, stacked and 100 % bars | The same to the right and also to the left | to the left |
| Line; stacked; 100 % | Lines; stacked lines; shares as lines | stacked, shares |
| Lines with markers; smoothed line | A look of each line | yes |
| Area; stacked; 100 % | Areas; stacked; shares | |
| Pie; exploded pie | Pie; a slice pulled out | yes |
| Pie of pie; bar of pie | The small parts as a circle or a bar | yes |
| Doughnut with one or several rings | Donut; rings | several rings |
| Scatter with signs, straight or smooth lines | XY chart | smooth |
| Bubble | Bubbles | |
| Stock: high-low-close, open-high-low-close, each with volume | Price chart | high-low-close |
| Radar; with markers; filled | Radar as lines, lines with points, areas | lines |
| Contour; wireframe contour (surface from above) | Contours; contour lines | lines |
| Treemap; sunburst | Hierarchy charts | |
| Histogram; Pareto; box and whisker | Statistical charts | |
| Waterfall; funnel | Waterfall; funnel | |
| Filled map | Maps of countries | in the builder |
| Combination with a second axis | Two marks, each with its axis | yes |
| Trendlines: linear, logarithmic, polynomial, power, exponential, moving average | Trends of a series | four curves |
| Error bars; sparklines | Error bars; sparklines | |
| Everything in 3D, with cylinders, cones and pyramids | Left out | |

## Success criteria

- Each row of the table except the last can be made in the chart builder or, where it is a detail of a chart, by the host.
- A reader finds the value of each bar, line and part by keyboard and in the table.

## Assumptions and dependencies

- Architecture v7 names the Cargo features. `charts-special` now includes `charts-financial` and `charts-network`, because the
  chart builder offers their charts.

## Decisions and alternatives

- **A smooth line never leaves its values.** The usual curves of drawing programs swing beyond the highest value and show
  something that was not measured. Here the curve rises and falls only where the values do.
- **A second axis begins where the first does.** WHERE both ranges have zero, the zeros lie at one height, so that bars and
  line can be compared with it.
- **One pie shows its names beside it.** A legend is used only for several rings and where parts stand beside the circle.
- **Colors of parts beside the circle** are those that the same parts would have in it.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Can stacked lines be smooth? | No; one could cross another between two values (`SPR-004`) |
| More than two axes? | No; three cannot be read |
| Where do names stand beside bars to the left? | On the right, where the bars begin (`SPR-005`) |

## Risks

| Risk | Level | Response |
|---|---|---|
| Two axes suggest a relation that is not there | medium | The legend says which axis a series has, and one axis can be chosen |
| Stacked lines are read as plain lines | medium | The axis has the sum, the readout has each value |
| Many small slices | medium | Parts beside the circle; names that have no room are in the readout and the table |

## Open points

None.

## Release and rollback

All items are new. It is taken back by a release without them; stored recipes of the chart builder with a new kind are then
refused with an error.
