# core-charts: requirements (feature, v2)

Normative, *EARS* style. IDs `CHT-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Model

- **CHT-001** A `ChartSpec` SHALL name the chart, both axes, the series in order and the reference marks. Creating a
  `ChartState` SHALL return the first error of `errors`.
- **CHT-002** Lines, steps, areas, bars and points SHALL be possible together in one chart.
- **CHT-003** On an axis of categories, the samples of a series SHALL belong to the category of their position. Several
  bar series SHALL stand side by side within the category, in the order of the series.
- **CHT-004** The first viewport, and the one after a reset, SHALL show all data of the shown series and all reference
  marks. If a shown series has bars or areas, it SHALL include zero, except on a logarithmic axis. It SHALL follow
  `headroom`. Values that are one, or too close for 64-bit arithmetic to divide their range, SHALL be in a window
  around them, whatever their size.
- **CHT-005** When the host replaces the chart with `set_spec`, then viewport, hidden series, selection and current item
  SHALL stay where the new data have them (`RKE-036`). If the kind of an axis changes, or the chart had no data, the
  viewport SHALL be that after a reset and there SHALL be no selection.
- **CHT-006** Hiding or showing a series SHALL NOT change the viewport. The last shown series cannot be hidden.
- **CHT-007** `ChartState::values_at` SHALL give, for each shown series, the original sample nearest to an x value
  within the distance of `values_at`. It SHALL give a missing value as missing, never as zero (`RKE-034`).
- **CHT-008** Every value that a chart reports SHALL be the one that the host gave, whatever position the chart draws
  it at (`RKA-033`). The library's texts SHALL write it with the digits that identify it: a whole number in full up to
  2^53, an exponent only below 10⁻⁶ or above 2^53, and the milliseconds of a time that has them. Labels at ticks, and
  values that the library computes, MAY be shorter. Shown numbers and days SHALL have the groups, separators and month names of
  the `Kit`; sheets and files SHALL have the plain values.

## Summary and table

- **CHT-010** `ChartState::summary` SHALL give, for each shown series, the facts of `summary`, computed from all its
  data and not only from the visible part.
- **CHT-011** `ChartState::table` SHALL have one row for each x value of the shown series, in ascending order, and one
  column for each of them. It SHALL be made from the same data as the chart (`RKA-046`). Where a series has several
  samples at one x, each SHALL have a row.
- **CHT-012** The table SHALL tell a missing value from an x value where the series has no sample.
- **CHT-013** The view SHALL build only the table rows near the visible part.

## Drawing

- **CHT-020** Series SHALL differ by dash pattern or mark in addition to color (`RKA-040`), and the legend SHALL show
  the same pattern, mark and color. Bars SHALL differ by their fill, as `bar_looks` defines, and SHALL carry no mark.
- **CHT-021** Reference lines and bands SHALL be drawn with the paint role `Annotation`, below the series, with their
  label. The label SHALL stand beside the line or in the band at the first place of `reference_label` where it covers no bar,
  line, point or other label; where there is none it SHALL be left out. The summary SHALL always name the marks and their values.
  The marks SHALL NOT be hit by the pointer.
- **CHT-022** While data are loading, empty or failed, the chart SHALL show the preset of `view.patterns` in its place
  and keep its size.
- **CHT-023** The titles of the axes SHALL be shown at the axes, as `axis_titles` defines: nearer to the labels of their axis than to
  anything else. The title of the chart SHALL be shown above it,
  unless the host turns that off.
- **CHT-024** A chart too small for its legend, titles or toolbar SHALL leave them out in the order of `small`, before
  the plot becomes smaller than its least size.
- **CHT-025** The title and the toolbar SHALL share one line. Where they do not fit, the buttons that `toolbar.kept` names SHALL
  stay there with one button more that shows and hides the others in a line below. A title that is still too long SHALL wrap.
- **CHT-026** The legend SHALL be quieter than the data: an entry has no ground of its own, and that of a hidden series is
  paler and struck through.
- **CHT-027** On axes of numbers and times the data SHALL have room on all sides, as `headroom` defines, except at a base that bars or
  areas stand on, and at the newest value of a chart that follows its data.
- **CHT-028** Title, legend, the title of the y axis and notes SHALL begin at one left edge.

## Pointer and keyboard

- **CHT-030** While the pointer is over the plot, or an item is current, a tooltip SHALL show the x value and the values
  of `values_at`. It SHALL stay inside the chart and SHALL NOT take pointer input.
- **CHT-031** The chart SHALL be one tab stop with the keys of `keys`. The buttons of the toolbar and legend SHALL be
  tab stops of their own.
- **CHT-032** Every action by pointer SHALL also be possible by keyboard.
- **CHT-033** Each completed action SHALL report one `ChartEvent`. Moving the pointer or the current item SHALL report
  none, except `ViewportChanged` when a step moves the window; a step that also extends the selection SHALL then
  report `ViewportChanged` and `SelectionChanged`.
- **CHT-034** Turning the wheel over a chart SHALL zoom it only while the chart has the focus or a modifier key is held.
  Otherwise the page around it SHALL scroll.

## Assistive technology

- **CHT-040** The chart SHALL have a role, its title as name and its summary as description (`RKA-045`).
- **CHT-041** While the user moves by keyboard, the chart SHALL announce the series, x value and value of the current
  item. A missing value cannot be current.
- **CHT-042** A legend entry SHALL be a toggle button with the state of its series.
- **CHT-043** The table SHALL be a table with column headers and SHALL take the place of the plot while it is shown.
- **CHT-044** Every supplied text SHALL come from `Messages`. The host SHALL be able to format x values and values.

## Sparkline

- **CHT-050** `Sparkline` SHALL draw one series without axes, labels and input, as a line, an area or bars, and mark the
  last value on request. A missing value SHALL be a gap.
- **CHT-051** It SHALL be an image for assistive technology, with a name by the host and its summary as
  description. The samples of a `SparklineData` that the host keeps SHALL be read once.

## Quality

- **Interaction capability (operability):** at a width of 360 points on touch, title and tools take at most 50 points of height,
  and 100 % of the targets measure at least 44 by 44 points (`CHT-025`, `CHT-026`).
- **Functional suitability (correctness):** 0 labels of reference marks cover a bar, line or point (`CHT-021`).

- **CHT-060** A chart of 100,000 samples SHALL repeat no step of the engine except the overlay while the pointer or the
  current item moves within the viewport (`RKA-031`), and SHALL NOT compute the summary or table again.
- **CHT-061** No data and no input SHALL make a chart panic.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the data of the host may come from anyone. *Tampering:* a
description is checked whole before it is used, and an invalid one changes nothing (`CHT-001`, `CHT-005`). *Denial of
service:* lines and areas are reduced to the size of the plot, points and bars are drawn one by one, so the host
limits their number for untrusted data; the summary and table are computed once for each change (`CHT-060`), only
visible rows are built (`CHT-013`), and no data make a chart panic (`CHT-061`). *Information disclosure:* errors name
positions and identities, never values (`RKA-060`). *Spoofing*, *repudiation* and *elevation of privilege* do not
apply: the host acts on events in its own process.

**Data and class:** the samples, titles and labels of the host, in memory only; class set by the host. The summary and
table show them to assistive technology as the chart shows them to the eye. **Retention and deletion:** nothing is
stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
