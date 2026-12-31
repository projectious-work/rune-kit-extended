# range-charts: overview (feature, v1)

Non-normative. Requirements (`RGC-NNN`) are in `requirements.md`; names and limits in `interfaces.toml`.

## Goal

Users compare a usual and a high value of each row at one glance, and see when single events happened (roadmap F-122).

## Scope and non-goals

1. **Model** (`model.chart`): rows with two values, their computation from raw values, and rows of events.
2. **View** (`view.charts`): two more kinds of `SpecialChart`.

**Non-goals:** more than two points in a row; a direction of the change; editing by dragging a point.

## Success criteria

- A reader says of each row whether it is always slow, sometimes slow or quick, without reading a number.
- The chart needs one line of text for each row.

## Assumptions and dependencies

- Architecture v7 names the Cargo feature `charts-special`.
- `SpecialChart` of scientific-charts v1 gives readout, table, keys and events.

## Decisions and alternatives

- **A new kind, not an extension of the connected points.** `point-charts@v1` is frozen and compares any number of
  series, each with its own color and sign, on a full chart with two axes. Here the look carries the meaning: hollow
  is the usual value, filled the high one, both values stand beside the row, and a single row works without any axis.
- **Percentiles from raw values.** Hosts often have the durations, not their percentiles; `of_values` saves them a
  second library.
- **Events belong here,** because they are read the same way: names at the left, one scale for all rows.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Where does the scale begin? | At zero, so that a point further right is slower by as much as it looks (`RGC-003`) |
| Which percentiles? | The host says so, and names them (`RGC-004`, `RGC-006`) |

## Risks

| Risk | Level | Response |
|---|---|---|
| Readers do not know what the points mean | medium | The legend names them, and the gallery shows an explanation with four examples |
| Events at the same time cover each other | low | Table and readout have each of them |

## Open points

None.

## Release and rollback

All items are new. It is taken back by a release without the feature; no stored data depend on it.
