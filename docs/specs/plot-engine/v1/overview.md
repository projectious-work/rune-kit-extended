# plot-engine: overview (feature, v1)

Non-normative. Requirements (`PLE-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Charts and planning views share scales, time axes, zoom, hit testing and drawing (`RKE-033` to `RKE-036`).

## Starting point

`rendering-trial@v2` built and measured a first engine: linear, time and band axes, line, bar, scatter, candle and
interval layers, zoom, pan, hover, hit testing and the drag of an interval. This feature keeps all of it. It adds what
the frozen product requirements still miss: logarithmic axes, areas, bridged gaps, range selection, following new
data, a current item for the keyboard, labels beside the plot, and colors from the design tokens.

## Design notes

- **What a logarithmic axis cannot show is missing, not wrong.** Zero and negative values are left out and counted, so
  that a chart can say so.
- **Labels beside the plot.** In the trial the labels lie on the lines and are hard to read there. The room for them
  is rounded up to steps, so that the plot does not shake while the numbers change.
- **The user wins over the data.** Following new data stops when the user pans or zooms.
- **The engine draws and reports.** Summary, table, legend, tooltip text and announcements belong to the charts (F-11).

## Not in scope

The extension point `Mark` of the architecture (`RKA-067`, `RKE-061`): the layers are a closed set, and a host cannot
add a kind of its own.

## Relation to rendering-trial

The trial's mapping of paint roles to colors is replaced by the token mapping of `paint_role` (`PLE-040`). Its
acceptance test of these colors changes with this specification; all its other tests stay as they are.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| P1 | The trial fixed the color of each role; the design tokens of F-04 differ (order of the series, axis, crosshair). Which holds? | The tokens, so that a theme can change them |
| P2 | Should labels beside the plot be the default? | Yes; the host can put them inside, as in the trial |
| P3 | A second y axis on the right? | Not in v1; it often misleads, and linked charts one above the other show the same |
| P4 | Logarithms of a base other than 10? | Not in v1 |
