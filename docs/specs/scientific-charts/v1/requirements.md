# scientific-charts: requirements (feature, v1)

Normative, *EARS* style. IDs `SCC-NNN` are unique in this slug and never reused.

## Records with many variables

- **SCC-001** Records SHALL have two to `special.variables` variables; fewer give `invalid_domain`. A record names
  its group by its place among the groups; an unknown one gives `unknown_id`.
- **SCC-002** A scatter matrix SHALL show each pair of variables once as points below the diagonal, how each
  variable spreads on the diagonal and the correlation by Pearson of each pair above it.
- **SCC-003** A correlation SHALL use the records that have both values. For fewer than three of them, or a variable
  that is always the same, it SHALL be left open. A hidden group SHALL take no part in the matrix, neither in its
  histograms nor in its correlations.
- **SCC-004** Parallel axes SHALL show each record as a line over all axes. A missing value interrupts the line; a
  value between two gaps is a sign.
- **SCC-005** A user SHALL choose a range on an axis by dragging along it, or by keyboard as `interfaces.keys` says.
  Records outside any range become quiet; a record without a value on that axis is outside. The note says how many
  are inside. A press on the axis or Backspace removes the range. New data keep the range of a variable with the
  same title and unit. `RangesChanged` reports each completed change once.
- **SCC-006** Matrix and parallel axes SHALL share one state with its groups and ranges; a switch and the key V
  change the picture.

## Fields

- **SCC-010** A field SHALL have one value for each crossing of rising places along x and y. A missing value leaves
  a hole that no line crosses.
- **SCC-011** Lines SHALL stand at round levels unless the host gives them; between places they lie where the
  straight line between the values has the level. A line carries its level where there is room; it
  stops on both sides of the number, which has no box (`PLE-049`).
- **SCC-012** A field SHALL be shown as contours or as cells; a switch and the key V change the picture. The legend
  gives the smallest and the largest value.

## Spectrogram

- **SCC-020** `spectrogram` SHALL compute levels in decibels, 0 for a sine wave of amplitude 1, from pieces weighted
  by a Hann window. The window SHALL be a power of two from 8 to 256; another gives `invalid_domain`.
- **SCC-021** The pieces SHALL overlap by at least half, or have gaps between them where there would be more than
  150. Levels below -120 decibels are shown as -120.

## Hexagons

- **SCC-030** Each point with two finite values SHALL be counted in exactly one hexagon; the others are counted in
  the note. The sum of all cells SHALL equal the number of counted points.
- **SCC-031** The width of a chart SHALL hold 4 to 60 hexagons; another number gives `invalid_domain`. Darker means
  more points, and the legend gives the largest count.

## Reading and input

- **SCC-050** Each chart SHALL have a readout at the pointer or current item, a table in the place of the picture
  (key T) with every record or cell, and a text summary for assistive technology.
- **SCC-051** Every action SHALL be possible by keyboard as `interfaces.keys` says, and a new current item SHALL be
  announced.
- **SCC-052** A press or a tap SHALL make the item there the current one and keep its readout; Enter SHALL report
  `Activated` once. Escape SHALL clear the current item.
- **SCC-053** Groups SHALL be told apart by more than color.
- **SCC-054** Numbers in a picture may be shortened to fit; the readout and the table SHALL show them in full, and
  computed numbers rounded without a visible difference.
- **SCC-055** Each completed user action SHALL be one event; the component changes no host data. Pictures SHALL be
  computed when data, size, texts or choices change, not each frame.
- **SCC-056** The chart SHALL be usable at a width of 360 points. Labels that do not fit SHALL be left out or
  shortened, never drawn over each other; their full text stands in the readout and the table.

## Quality

- **SCC-060** **Performance efficiency (capacity):** 2,000 records with 12 variables, fields of 20,000 values,
  2,000,000 samples and 100,000 points are accepted; more are refused.
- **SCC-061** **Interaction capability (accessibility):** 100 % of the records and cells stand in the table and can
  be reached by keyboard.

## Security and data

- **SCC-070** Input is the host's and may be hostile: too many items, repeated identities, numbers that are not
  finite and empty data SHALL give an error of `errors` or a chart that says so, never a panic. Titles SHALL be
  shown as text only. Nothing is read, written, sent or logged.
