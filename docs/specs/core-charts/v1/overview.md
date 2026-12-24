# core-charts: overview (feature, v1)

Non-normative. Requirements (`CHT-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users explore line, step, area, bar and scatter charts by pointer and keyboard, read them as a table, and see
sparklines in small places (`RKE-033` to `RKE-037`).

## Scope

`model.chart` describes a chart and answers questions about its data: summary, table, values at a place. `view.charts`
draws it with the plot engine and adds legend, tooltip, toolbar, keyboard and announcements. The engine gets one new
kind of layer, for reference lines and bands.

Not in scope: candlesticks (F-12), statistical charts (F-16), stacked bars and areas, a second y axis, writing CSV or
PNG files. The table gives the values that the file export will write.

Also not in scope, although the architecture names them as extension points (`RKA-067`, `RKE-061`): a `Tooltip` of
the host, and marks of the host. `Mark` is a closed set.

## Design notes

- **One chart, one tab stop.** The arrow keys walk through the values, as in a grid. Everything that the pointer can do
  has a key or a button.
- **The tooltip shows every series at that place**, because comparing them is the usual question.
- **Hiding a series does not change the vertical axis.** Otherwise the other series would seem to change. Reset fits
  the axis to what is shown.
- **The summary holds facts only**: range, smallest, largest, first and last value and the number of missing ones. It
  names no trend, which would be an interpretation.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| C1 | Stacked bars and areas already in v1? | No; they need their own rules for negative and missing values |
| C2 | Should a chart animate when its data change? | No; values should be readable at once |
| C3 | Should the value axis of a line chart start at zero? | No; for bars and areas always, for lines the data decide |
| C4 | More than 5 series repeat the colors. Is telling them apart by dashes and marks enough? | Yes; the documentation advises at most 5 |
