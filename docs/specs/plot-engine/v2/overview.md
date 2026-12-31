# plot-engine: overview (feature, v2)

Non-normative. Requirements (`PLE-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Charts and planning views share scales, time axes, zoom, hit testing and drawing (`RKE-033` to `RKE-036`).

## Starting point

`rendering-trial@v2` built and measured a first engine: linear, time and band axes, line, bar, scatter, candle and
interval layers, zoom, pan, hover, hit testing and the drag of an interval. This feature keeps all of it. It adds what
the frozen product requirements still miss: logarithmic axes, areas, bridged gaps, range selection, following new
data, a current item for the keyboard, labels beside the plot, and colors from the design tokens.

## Scope and non-goals

In scope of version 2: where the ticks of a time axis stand beyond two weeks, and the default texts of all ticks. Not in scope:
weeks that begin on a Monday, local time zones, and a new kind of layer: the extension point `Mark` of the architecture (`RKA-067`,
`RKE-061`) stays out, because the layers are a closed set.

## Success criteria

- A time axis over 60 days shows at least 3 labels at a width of 360 points (journey J1, step 4).
- A chart that sets its own texts looks as before.

## Assumptions and dependencies

- The product runs on the calendar in UTC. Hosts that need local days hand over shifted times or their own texts.
- The month names come from the texts of the application.

## Design notes

- **What a logarithmic axis cannot show is missing, not wrong.** Zero and negative values are left out and counted, so
  that a chart can say so.
- **Labels beside the plot.** In the trial the labels lie on the lines and are hard to read there. The room for them
  is rounded up to steps, so that the plot does not shake while the numbers change.
- **The user wins over the data.** Following new data stops when the user pans or zooms.
- **The engine draws and reports.** Summary, table, legend, tooltip text and announcements belong to the charts (F-11).
- **Months, not 50 days.** A line at 20 April says nothing by itself; a line at 1 April does.
- **A mark for every label**, taken over as a pattern from Matplotlib: the eye goes from the text over the mark to the grid line. The
  mark points outward, so that it never looks like data.
- **Left out, not moved.** A label pushed inward stands beside its line and says a wrong place. The next label is right.
- **The year once.** A year in every label takes the room that a second or third label needs.

## Relation to rendering-trial

The trial's mapping of paint roles to colors is replaced by the token mapping of `paint_role` (`PLE-040`). Its
acceptance test of these colors changes with this specification; all its other tests stay as they are.

## Decisions and alternatives

| No. | Question | Decision |
|---|---|---|
| P1 | The trial fixed the color of each role; the design tokens of F-04 differ (order of the series, axis, crosshair). Which holds? | The tokens, so that a theme can change them |
| P2 | Should labels beside the plot be the default? | Yes; the host can put them inside, as in the trial |
| P3 | A second y axis on the right? | Not in v1; it often misleads, and linked charts one above the other show the same |
| P4 | Logarithms of a base other than 10? | Not in v1 |

## Risks

| Risk | Level | Response |
|---|---|---|
| A host compares the reported step of a time axis with its own numbers | low | The reported step beyond two weeks stays a number of whole days |
| Months are not equally wide | low | The ticks stand at the true start of each month |

## Open points

None.

## Release and rollback

Users have to do nothing. The change is taken back by a release with version 1; no stored data depend on it.
