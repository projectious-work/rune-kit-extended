# scientific-charts: overview (feature, v1)

Non-normative. Requirements (`SCC-NNN`) are in `requirements.md`; names and limits in `interfaces.toml`.

## Goal

Users compare many variables, and read contours, spectra and thousands of points (roadmap F-29).

## Scope and non-goals

1. **Model** (`model.chart`): records with correlation and ranges, fields with their contours, the spectrogram and the count in hexagons, as plain functions.
2. **View** (`view.charts`): `SpecialChart` over one `SpecialState`; drawing in `view.render`.

**Non-goals:** surfaces in three dimensions (F-106); live spectra; a choice of windows; editing of data.

## Success criteria

- A reader finds the records that lie in two ranges at once without a query.
- Contours of a computed field lie at their true place in every tested case.
- A test tone appears in the spectrogram at its frequency and level.

## Assumptions and dependencies

- `core-charts` and `statistical-charts` are frozen and built; readout, table and keys follow them.
- Architecture v7 names the Cargo feature `charts-special`.

## Decisions and alternatives

- **Range by drag.** A range on an axis is the known way for parallel axes; a filter form beside the chart was rejected, because it needs room and hides the axis.
- **A field is one component.** Contours and cells show the same values, so a spectrogram is a field with levels in decibels.
- **Correlation as a number.** A color for each would repeat it and be hard to read.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| How many variables at most? | 12, so that a matrix stays readable (`SCC-001`) |
| Are lines smoothed? | No. A smooth line would claim values that were not measured (`SCC-011`) |
| What does 0 decibels mean? | A sine wave of amplitude 1 (`SCC-020`) |

## Risks

| Risk | Level | Response |
|---|---|---|
| Hosts give more data than a picture can show | low | Limits give an error with the name of the limit |
| A drag along an axis and scrolling a page fight on a phone | medium | A drag that starts on an axis belongs to it; everywhere else the page scrolls |
| Correlation is read as cause | low | The chart shows the points beside the number |

## Open points

None.

## Release and rollback

All items are new. The texts of these charts are an extension of the Kit, so no host has to add any. It is taken back by
a release without the feature; no stored data depend on it.
