# gauge-charts: overview (feature, v1)

Non-normative. Requirements (`GAC-NNN`) are in `requirements.md`; names and limits in `interfaces.toml`.

## Goal

Users read progress to a goal, stages and profiles (roadmap F-100).

## Scope and non-goals

1. **Model** (`model.chart`): checked goals, stages and profiles with their computed shares.
2. **View** (`view.charts`): `SpecialChart` over one `SpecialState`; drawing in `view.render`.

**Non-goals:** moving pointers and animated dials; editing a target in the chart; dials in three dimensions.

## Success criteria

- A reader says from the picture whether a goal is reached, and reads its exact value.
- No missing value looks like zero in any tested set of data.

## Assumptions and dependencies

- `core-charts` and `statistical-charts` are frozen and built; readout, table and keys follow them.
- Architecture v7 names the Cargo feature `charts-special`.

## Decisions and alternatives

- **One component for all special charts.** Readout, table, keys, legend and events are the same for every kind, so a host learns them once. A component for each kind was rejected.
- **The value stands in words.** Dials are hard to compare, so the number and the band stand in the middle.
- **Bands in gray behind bars.** Colors behind the bar would compete with the value; the gauge has a thin colored rim and names the band.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| A value beyond its scale? | Drawn at the end; the readout gives the true value (`GAC-002`) |
| A radar with fewer than three axes? | Refused (`GAC-020`) |
| Does a funnel sort its stages? | No, the order of the host counts (`GAC-012`) |

## Risks

| Risk | Level | Response |
|---|---|---|
| Hosts give more data than a picture can show | low | Limits give an error with the name of the limit |
| Areas of a radar mislead | medium | The outline is the main sign, the fill is light, and values stand in the table |

## Open points

None.

## Release and rollback

All items are new. The texts of these charts are an extension of the Kit, so no host has to add any. It is taken back by
a release without the feature; no stored data depend on it.
