# band-charts: overview (feature, v1)

Non-normative. Requirements (`BND-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

People see how sure a value is and where a result is above or below its plan.

## Scope and non-goals

`Series::band` draws the area between two values, `Series::deviation` the band around a running mean,
`ChartSpec::difference` the area between two lines, and `Series::errors` a range at each value.

**Non-goals:** computing forecasts or confidence, gradients inside a band, error bars along x, the difference of more than two lines,
stacked bands.

## Success criteria

- Each range can be read as two numbers in the tooltip and the table.
- Above and below differ by more than color: the lines themselves show it, and the tooltip says the difference.
- A band and its line are seen as one thing.

## Assumptions and dependencies

- `core-charts` is frozen and built; these charts are descriptions for its chart and inherit its keys, table, summary, tooltip, legend, zoom and colors.
- The host computes forecasts and their likely ranges.

## Decisions and alternatives

- **A band is a series.** It has a name, a place in the legend and a row in the table, and it can be hidden.
- **A band can take the color of its line.** Its edges keep a pattern of their own.
- **Difference by area, not by a third line.** The question is where and how much, and the area answers both.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Forecast lines computed by the library? | No; a forecast needs its own rules |
| Several bands of growing certainty? | Yes, as several series; no rule of its own |
| Bollinger bands as an indicator of the price chart? | Not here; `Series::deviation` gives them for any line |

## Risks

| Risk | Level | Response |
|---|---|---|
| Readers take a band for a guarantee | low | The host names it; the examples say likely range |
| Green and red mean good and bad to many | medium | The host chooses which line is compared with which; the documentation says that above is green |

## Open points

None.

## Release and rollback

The charts come with the next minor release of the library. They show only where a host asks for them, and no stored data depend on
them, so they are taken back by a release without them. A host that matches every kind of `Mark`, `PaintRole` or `Primitive` has to add the new ones.
