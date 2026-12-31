# chart-builder: overview (feature, v1)

Non-normative. Requirements (`CBU-NNN`) are in `requirements.md`; names and limits in `interfaces.toml`.

## Goal

Users put a chart together from their data without code (roadmap F-105).

## Scope and non-goals

1. **Model** (`model.chart`): the table, the recipe and how it becomes the specification of a chart.
2. **View** (`view.charts`): `ChartBuilder` over one `BuilderState`.

**Non-goals:** formulas and computed columns; filters (a grid has them); joining tables; colors and texts of the chart; storing by the library itself.

## Success criteria

- A user builds bars by region and product from a table of orders in four choices.
- A stored recipe gives the same chart after a restart of the host.

## Assumptions and dependencies

- `core-charts` and `statistical-charts` are frozen and built; readout, table and keys follow them.
- `spreadsheet-charts@v1` names the kinds that are offered.
- Architecture v7 names the Cargo feature `charts-special`.

## Decisions and alternatives

- **A recipe instead of a specification.** It is small, can be stored and stays valid when rows are added.
- **Choices instead of dragging columns.** Lists work by keyboard, by touch and at 360 points. Dragging can be added later over the same recipe.
- **Existing charts.** The builder draws nothing itself, so its charts have the same readout and table as all others.

- **The host draws maps.** Maps carry the borders of the world and are a feature of their own; the builder gives the names and
  values, so that no application has to include them.
- **More choices than height.** The choices beside the chart scroll; their number follows the kind.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Too many places or series? | A sentence with the number instead of a picture (`CBU-005`) |
| Who stores a recipe? | The host (`CBU-020`) |
| What happens to missing values? | Left out and counted (`CBU-004`) |

## Risks

| Risk | Level | Response |
|---|---|---|
| A chart is chosen that does not suit the data | medium | Only fitting columns are offered; the first chart is suggested by the kinds of the columns |
| A new kind of chart breaks stored recipes | low | The stored form has a version; kinds are only added |

## Open points

None.

## Release and rollback

All items are new. The texts of these charts are an extension of the Kit, so no host has to add any. It is taken back by
a release without the feature; no stored data depend on it.
