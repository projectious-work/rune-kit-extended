# statistical-charts: requirements (feature, v2)

Normative, *EARS* style. IDs `STA-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Model

- **STA-001** A `StatSpec` SHALL name the chart, both axes and the data of one kind. Creating a `StatisticalState`
  SHALL return the first error of `errors`; invalid data SHALL change nothing.
- **STA-002** `StatSpec::figures` SHALL compute every number that the chart shows, from all data.
- **STA-003** A value that is missing, one that is not finite and one outside the edges SHALL each be counted apart and
  SHALL NOT be taken as zero or dropped without that count (`RKE-034`).

## Histogram

- **STA-010** Bins SHALL follow `binning`: a number of bins, a width, or edges. Each bin includes its lower edge and
  not its upper edge; the last includes both. Where a number of bins cannot divide the range of the values, because
  they are one or too close, the range SHALL be widened around their middle.
- **STA-011** The summary SHALL state the rule of the bins, including the rule of the edges.
- **STA-012** The height of a bin SHALL be its count. Where bins differ in width the summary SHALL say so.

## Box plot

- **STA-020** Quartiles and median SHALL follow `quartiles`: linear interpolation between the ordered values.
- **STA-021** Whiskers SHALL reach the furthest value within 1.5 interquartile ranges of the box; values beyond SHALL
  be outliers, drawn as marks and counted.
- **STA-022** The summary SHALL name the quartile method. A group without values SHALL be shown and said to have none.

## Heatmap

- **STA-030** Each axis SHALL be a list of categories or a list of bin edges. The values SHALL be given by cell, or
  counted by the model from points on two binned axes.
- **STA-031** A cell without a value SHALL differ from a cell of zero by shape, not only by color.
- **STA-032** The color scale SHALL be sequential, or diverging about a middle with equal reach on both sides, and
  SHALL have a legend with its ends.
- **STA-033** Each value SHALL be readable without color: in its cell where the values of all
  cells in view fit, and always in the readout and table. The value in a cell SHALL have no box: its ink SHALL be the
  color of text in all cells, and the colors of the scale SHALL be light enough, in a dark appearance deep enough, that it has at least
  6:1 on each of them, and in a theme whose text has less than 9:1 on a card two thirds of that, but at least 4.5:1.
- **STA-034** The first category row SHALL be the top one; the first binned row SHALL be the lowest.

## Waterfall and Pareto

- **STA-040** A waterfall SHALL begin with its start, then changes, subtotals and at most one end, which is last.
  Subtotals and the end SHALL be computed from the start and the changes.
- **STA-041** A missing or not finite change SHALL leave the running total unchanged, be shown as a gap, and be counted
  in the summary.
- **STA-042** A rise SHALL differ from a fall and from a total by shape as well as color, and the legend SHALL say how.
- **STA-050** Pareto bars SHALL be sorted by value, largest first, equal ones in the order given; categories without a
  value come last and are not in the total.
- **STA-051** The share of a bar SHALL be the sum of the values up to and including it, divided by the total; there is
  none for a total of zero. A negative value SHALL be refused.

## View and input

- **STA-060** While the pointer is over an item, or an item is current, a readout SHALL give its values. It SHALL NOT
  take pointer input.
- **STA-061** The chart SHALL be one tab stop with the keys of `keys`; every action by pointer SHALL have a key.
- **STA-062** Each completed action SHALL report one `StatisticalEvent`. Moving the pointer or the current item
  SHALL report none, except `ViewportChanged` when a step moves the range.
- **STA-065** The host SHALL be able to mark one item as chosen. The mark SHALL differ by shape, not only by color,
  and the name of the item and the summary SHALL say it.
- **STA-063** Dragging, the wheel and the zoom keys SHALL change the range along x only, within the data.
- **STA-064** The wheel SHALL act on the chart only while it has the focus or a modifier key is held.

- **STA-066** Values SHALL stand on all bars in view or on none, and SHALL NOT cover the line of the cumulative sum: the value
  of a Pareto bar stands inside it, or above it where the bar is too low.
- **STA-068** The axis of the bins of a histogram SHALL have the room of `CHT-027` on both sides. Cells of a heatmap SHALL fill the plot.
- **STA-067** Title, axis titles, toolbar and shown numbers SHALL follow `CHT-008`, `CHT-023`, `CHT-025` and `CHT-028` of `core-charts@v2`.

## Assistive technology

- **STA-070** The chart SHALL have a role, its title as name and its summary as description (`RKA-045`). The summary
  SHALL state facts only and no judgement.
- **STA-071** While the user moves by keyboard, the chart SHALL announce the current item.
- **STA-072** A table of all items SHALL take the place of the plot on request (`RKE-037`). Only the rows near the
  visible part SHALL be built.
- **STA-073** Every supplied text SHALL come from `Messages`; the host SHALL be able to format values.

## Quality

- **Functional suitability (appropriateness):** the share of bars in view with a value on them is 0 % or 100 % (`STA-066`).

- **STA-080** Statistics SHALL be computed only when the data change.
- **STA-081** No data and no input SHALL make the chart panic.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the data of the host may come from anyone. *Tampering:* the
description is checked whole before it is used (`STA-001`). *Denial of service:* the numbers of bins, groups, cells,
steps and categories have the limits of `limits`, so the marks of one frame are bounded; raw values are read once for
each change (`STA-080`); the summary names at most 12 items. *Information disclosure:* errors name positions and
identities, never values (`RKA-060`). *Spoofing*, *repudiation* and *elevation of privilege* do not apply: the host
acts on events in its own process.

**Data and class:** values and titles of the host, in memory only; class set by the host. **Retention and deletion:**
nothing is stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
