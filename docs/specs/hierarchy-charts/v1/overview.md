# hierarchy-charts: overview (feature, v1)

Non-normative. Requirements (`HRC-NNN`) are in `requirements.md`; names and limits in `interfaces.toml`.

## Goal

Users read treemaps, sunbursts and Sankey diagrams with exact values (roadmap F-27).

## Scope and non-goals

1. **Model** (`model.chart`): a checked hierarchy and a checked flow graph, and their layouts as plain functions.
2. **View** (`view.charts`): `HierarchyChart` (treemap or sunburst over one state) and `SankeyChart`; drawing in
   `view.render`.

**Non-goals:** chord diagrams and directed graphs (same Cargo feature, later). Editing values. Animated transitions. A host formatter
for values. Export.

## Success criteria

- A reader names the largest part of the gallery's data from the picture and its exact value from the table.
- The areas and widths equal the values in every tested set of data (model tests of the layouts).
- The sums shown equal the sums computed by hand for the gallery's data.

## Assumptions and dependencies

- `core-charts` is frozen and built; tooltip, table and keys follow it.
- The host's values are of one unit, so that they can be added.
- The Cargo feature `charts-network` is on.

## Decisions and alternatives

- **One state for treemap and sunburst.** They are two pictures of the same data, so a switch keeps the place. Two
  components were rejected, because a host would have to keep them in step.
- **Cargo feature.** `charts-network`: the architecture lists the families "Sankey, chord, directed graph, treemap" there. It was empty until
  now; `charts-statistical` holds the statistical charts. The sunburst is a second picture of the treemap's data, so it
  belongs to the same feature.
- **Nothing is repaired silently.** Differences, small parts and unusable values are drawn or listed.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| A parent's value differs from the sum of its parts: which is shown? | The larger one; the unexplained part is drawn as "Not assigned", and every difference is listed (`HRC-004`) |
| Flows that are too thin to see: merge or widen? | Widen and say how many; merging would change which flows exist (`HRC-034`) |
| Circles in a flow? | Refuse them (`HRC-030`); a picture of a circle needs another layout |
| Own formatting of values, such as currency? | Not in v1; a later version can add `format_value` |

## Risks

| Risk | Level | Response |
|---|---|---|
| Readers compare angles or areas badly | medium | Exact values stand in the readout and in the table |
| Widened thin flows look larger than they are | low | The note says how many flows were widened; the table has the exact values |
| Values without a unit are hard to read | low | The title can name the unit; own formatting is a later wish |

## Open points

None. The questions of the draft are settled above.

## Release and rollback

`Messages` gets more fields. A host that writes out all of them ends the list with `..Messages::default()`; other hosts
have to do nothing, because the component is used only where a host asks for it. It is taken back by a release without it; no stored data depend on it.
