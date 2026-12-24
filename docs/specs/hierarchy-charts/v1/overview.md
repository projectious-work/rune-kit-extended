# hierarchy-charts: overview (feature, v1)

Non-normative. Requirements (`HRC-NNN`) are in `requirements.md`; names and limits in `interfaces.toml`.

## Goal

Users read treemaps, sunbursts and Sankey diagrams with exact values (roadmap F-27).

## Parts

1. **Model** (`model.chart`): a checked hierarchy and a checked flow graph, and their layouts as plain functions.
2. **View** (`view.charts`): `HierarchyChart` (treemap or sunburst over one state) and `SankeyChart`; drawing in
   `view.render`.

## Cargo feature

`charts-network`: architecture v3 lists the families "Sankey, chord, directed graph, treemap" there. It was empty until
now; `charts-statistical` holds the statistical charts. The sunburst is a second picture of the treemap's data, so it
belongs to the same feature.

## Not in scope

Chord diagrams and directed graphs (same Cargo feature, later). Editing values. Animated transitions. A host formatter
for values. Export.

## Open questions

1. Parent value differs from the sum of its parts: which is shown? Recommendation: the larger one; the part of an own
   value that no child explains is drawn as "Not assigned"; every difference is listed (`HRC-004`).
2. Sankey nodes and links that are thinner than the smallest size: merge or widen? Recommendation: widen and say how
   many, because merging would change which flows exist (`HRC-034`).
3. Cycles in a flow: recommendation: refuse (`HRC-030`); a picture of a cycle needs another layout.
4. A host formatter for values (currency, units)? Recommendation: add `format_value` in a later version.
