# core-charts: overview (feature, v2)

Non-normative. Requirements (`CHT-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users explore line, step, area, bar and scatter charts by pointer and keyboard, read them as a table, and see
sparklines in small places (`RKE-033` to `RKE-037`).

## Scope and non-goals

`model.chart` describes a chart and answers questions about its data: summary, table, values at a place. `view.charts`
draws it with the plot engine and adds legend, tooltip, toolbar, keyboard and announcements. The engine gets one new
kind of layer, for reference lines and bands.

Not in scope: candlesticks (F-12), statistical charts (F-16), stacked bars and areas, a second y axis, writing CSV or
PNG files. The table gives the values that the file export will write.

Also not in scope, although the architecture names them as extension points (`RKA-067`, `RKE-061`): a `Tooltip` of
the host, and marks of the host. `Mark` is a closed set.

In scope of version 2: where title, tools and legend stand, where the label of a reference line stands, and how numbers and days
are written. Not in scope: fewer tools, and a legend that the user can move.

## Success criteria

- At a width of 360 points on touch, title and tools of a chart take one line (journey J1, step 4).
- A label of a line covers no bar, line or point (journey J1, step 1).
- The tests of version 1 pass, except those that ask for the changed look.

## Assumptions and dependencies

- `plot-engine@v2` writes the labels of the axes.
- Where title and all five buttons fit into one line, nothing folds.

## Design notes

- **One chart, one tab stop.** The arrow keys walk through the values, as in a grid. Everything that the pointer can do
  has a key or a button.
- **The tooltip shows every series at that place**, because comparing them is the usual question.
- **Hiding a series does not change the vertical axis.** Otherwise the other series would seem to change. Reset fits
  the axis to what is shown.
- **The summary holds facts only**: range, smallest, largest, first and last value and the number of missing ones. It
  names no trend, which would be an interpretation.
- **Room beside the data**, as in Matplotlib: a line that begins on the axis is hard to tell from it. Bars and areas stand on zero,
  because room below them would look like a value.
- **A free place, not a surface.** In v1 the label of a line stood on a surface of its own and could hide the top of a bar. A
  surface cannot make up for data that nobody sees.
- **The table stays in sight on a phone**, because fingers and wheel replace the zoom buttons but nothing replaces the table.
- **The other tools unfold in a line, not in a menu** as in the folded toolbar of other views, because people press a zoom
  button several times and a menu closes after each press.

## Decisions and alternatives

| No. | Question | Decision |
|---|---|---|
| C1 | Stacked bars and areas already in v1? | No; they need their own rules for negative and missing values |
| C2 | Should a chart animate when its data change? | No; values should be readable at once |
| C3 | Should the value axis of a line chart start at zero? | No; for bars and areas always, for lines the data decide |
| C4 | More than 5 series repeat the colors. Is telling them apart by dashes and marks enough? | Yes; the documentation advises at most 5 |

## Risks

| Risk | Level | Response |
|---|---|---|
| Users on a phone look for the zoom buttons | low | Two fingers zoom without them; the button with three points has a name |
| The label of a line is missing in a full chart | low | The summary names every line and its value |

## Open points

None.

## Release and rollback

Users have to do nothing. The change is taken back by a release with version 1; no stored data depend on it.
