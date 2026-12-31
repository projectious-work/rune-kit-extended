# distribution-charts: overview (feature, v1)

Non-normative. Requirements (`DIC-NNN`) are in `requirements.md`; names and limits in `interfaces.toml`.

## Goal

Users compare distributions, shares in two directions and many courses (roadmap F-103 without the index chart, which
`point-charts` or its neighbours of the core charts define).

## Scope and non-goals

1. **Model** (`model.chart`): density curves, the layout of a Marimekko chart and the bands of a horizon chart as plain functions.
2. **View** (`view.charts`): `SpecialChart` over one `SpecialState`, with a switch between the three pictures of a distribution.

**Non-goals:** the index chart; a choice of kernels; density in two dimensions (see hexagons in `scientific-charts`).

## Success criteria

- A reader sees two peaks in a group that a box plot hides.
- The areas of a Marimekko chart equal the values in every tested set of data.

## Assumptions and dependencies

- `core-charts` and `statistical-charts` are frozen and built; readout, table and keys follow them.
- Architecture v7 names the Cargo feature `charts-special`.

## Decisions and alternatives

- **Three pictures, one state.** They show the same groups, so a switch keeps the current group. Three components were rejected.
- **One color for all groups.** The rows are named, so a color for each would mean nothing.
- **The groups of `statistical-charts`.** A host that has a box plot passes the same `BoxGroup` values.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Which bandwidth? | Silverman's rule, or the host's (`DIC-001`) |
| Negative values in a Marimekko chart? | They have no area; they are listed (`DIC-011`) |
| How many bands in a horizon chart? | Three, or one to four (`DIC-020`) |

## Risks

| Risk | Level | Response |
|---|---|---|
| Hosts give more data than a picture can show | low | Limits give an error with the name of the limit |
| A smooth curve suggests values that do not exist | medium | The swarm shows every value, one key away |
| Horizon bands need practice | medium | The legend names the values of each band; the readout gives the exact value |

## Open points

None.

## Release and rollback

All items are new. The texts of these charts are an extension of the Kit, so no host has to add any. It is taken back by
a release without the feature; no stored data depend on it.
