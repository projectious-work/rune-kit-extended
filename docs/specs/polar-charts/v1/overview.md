# polar-charts: overview (feature, v1)

Non-normative. Requirements (`PLC-NNN`) are in `requirements.md`; names and limits in `interfaces.toml`.

## Goal

Engineers read data in the coordinates of their field (roadmap F-104).

## Scope and non-goals

1. **Model** (`model.chart`): polar series, mixtures and impedances with their computed places.
2. **View** (`view.charts`): `SpecialChart` over one `SpecialState`; drawing in `view.render`.

**Non-goals:** zoom in a circle; admittance grids; noise and gain circles; regions in a ternary diagram.

## Success criteria

- An engineer reads the ratio of a matched load without a calculator.
- Places equal those computed by hand in the model tests.

## Assumptions and dependencies

- `core-charts` and `statistical-charts` are frozen and built; readout, table and keys follow them.
- Architecture v7 names the Cargo feature `charts-special`.

## Decisions and alternatives

- **Compass as the default.** Wind, antennas and machines are mostly read from the top and clockwise; mathematics is one call away.
- **Amounts instead of shares.** A host need not divide first, and shares that do not add up to one cannot occur.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Does a ternary diagram need shares? | No, amounts in any unit (`PLC-010`) |
| Active loads with a negative resistance? | Outside the chart; listed (`PLC-021`) |

## Risks

| Risk | Level | Response |
|---|---|---|
| Hosts give more data than a picture can show | low | Limits give an error with the name of the limit |
| Sectors far from the middle look larger than their value | medium | Rings carry their values, and the readout gives the exact one |

## Open points

None.

## Release and rollback

All items are new. The texts of these charts are an extension of the Kit, so no host has to add any. It is taken back by
a release without the feature; no stored data depend on it.
