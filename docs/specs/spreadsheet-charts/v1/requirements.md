# spreadsheet-charts: requirements (feature, v1)

Normative, *EARS* style. IDs `SPR-NNN` are unique in this slug and never reused.

## Bars and lines

- **SPR-001** The host SHALL say which marks of a chart are stacked. Marks that are not SHALL stand at their own values in the
  same chart. Readout and table SHALL give the value of each series, not the sum.
- **SPR-002** Lines and areas on top of each other SHALL refuse negative values with `invalid_domain`, as shares do.
- **SPR-003** A line MAY have a sign at each of its values.
- **SPR-004** A line without corners SHALL go through every value and SHALL NOT rise above or fall below the two values
  beside it. Only the values themselves SHALL be items for pointer and keyboard. A stacked line SHALL refuse to be smooth, and so SHALL
  a line of a difference chart.
- **SPR-005** Bars SHALL grow up, to the right or to the left. To the left, the values SHALL rise from right to left, and the
  names SHALL stand on the right.

## Two axes

- **SPR-010** A chart MAY have a second axis of values on the right for the series that ask for it.
- **SPR-011** The second axis SHALL have its own title and round numbers at the grid lines of the first one. WHERE both ranges
  contain zero, both zeros SHALL stand at one height.
- **SPR-012** The legend SHALL say which series belong to the axis on the right. Readout, table and export SHALL give their
  values as the host gave them.
- **SPR-013** A second axis in a chart with bars to the side, or for series that show shares, SHALL give `invalid_domain`.

## Trends

- **SPR-020** A trend SHALL be linear, logarithmic, a polynomial of degree 1 to 6, a power, exponential or a moving average, by
  the least squares of the values, those of power and exponential by the logarithm of the values.
- **SPR-021** A trend that the values do not allow, such as a logarithm of a place below zero or too few values, SHALL give an
  error and never a curve that is not one.
- **SPR-022** A curved trend SHALL be drawn as a curve between the values too.
- **SPR-023** A trend SHALL be marked as calculated in the legend and readout.

## Prices

- **SPR-030** WHERE prices have no opening, a period SHALL be a line from the highest to the lowest price with a stroke at the
  close. No opening SHALL stand in the readout, the table, the text summary or the export.
- **SPR-031** The host MAY leave out the pane of volumes.

## Radar and contours

- **SPR-032** A radar chart SHALL be shown as areas, as lines with points or as lines, a field as contours, cells or contour
  lines, as the user chooses. The host SHALL say which one is first.
- **SPR-033** A contour line SHALL have the color of its value and its number, WHERE there is room for it.

## Pies and rings

- **SPR-040** A pie SHALL show each value as a part of the circle, from the top and clockwise, in the order of the host.
- **SPR-041** The name, value and share of each slice SHALL stand beside it, or below the circle WHERE there is no room.
- **SPR-042** Several rings SHALL show the same parts for several series, the first inside. A line of text SHALL name them
  from the inside to the outside.
- **SPR-043** WHERE the host names a first small part, that part and all after it SHALL be one gray slice in the circle and
  stand larger beside it as a circle or a bar. Their shares SHALL be those of the whole.
- **SPR-044** A slice MAY be pulled out. Missing and negative values SHALL have no slice and SHALL be named in the table.
- **SPR-045** The areas of the first 15 slices SHALL differ from each other.

## Quality

- **SPR-050** **Interaction capability (accessibility):** each chart SHALL have the readout, table, text summary, keys and export
  of its component, and SHALL be usable at a width of 360 points.
- **SPR-051** **Performance efficiency (capacity):** 100 slices and 8 rings are accepted; more are refused.

## Security and data

- **SPR-060** Input may be hostile: odd values, texts and degrees SHALL give an error of `errors` or a chart, never a panic.
  Titles SHALL be shown as text only. Nothing is read, written, sent or logged.
