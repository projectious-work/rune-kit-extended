# stacked-charts: requirements (feature, v1)

Normative, *EARS* style. IDs `STK-NNN` are unique in this slug and never reused.

## Stacks

- **STK-001** If a chart is stacked by values, then each bar SHALL begin where the shown one before it ends, in the order of the series, and the axis SHALL reach at least from zero to the highest sum. Areas SHALL stack likewise and apart from bars.
- **STK-002** Values below zero SHALL stack downward from zero, apart from the others. A missing value SHALL take no room and SHALL be told as missing.
- **STK-003** When a series is hidden, the others SHALL close the gap.
- **STK-004** If a chart is stacked by shares, then every stack whose sum is above zero SHALL fill the axis from 0 to 100 percent. The tooltip SHALL say the value and its share. The table SHALL keep the values.
- **STK-005** A stacked chart with a logarithmic value axis, with areas whose x places differ, or by shares with a value below zero SHALL be refused with `invalid_domain`.
- **STK-006** Neighbors in a stack SHALL be apart by a line in the color of the ground, and each part that has room SHALL carry the sign of its series.

## From left to right

- **STK-010** In a horizontal chart the categories SHALL run from top to bottom in the host's order. Up and Down SHALL move between categories, Left and Right between series.
- **STK-011** A horizontal chart SHALL always be shown whole; it SHALL have no zoom, pan and selection.
- **STK-012** Horizontal SHALL be allowed only for categories with bars and points; else the description is refused with `invalid_domain`.
- **STK-013** The names of the categories SHALL stand left of the plot and take at most a part of its width. A longer name SHALL be shortened with an ellipsis; the tooltip and the table SHALL have all of it.

## Sizes and appearances

- **STK-020** At a width of 390 points names, values and tools SHALL stay within the chart without covering each other. Light and dark SHALL both work.

## Quality

- **Functional suitability (correctness):** the ends of the stacks equal the sums of the shown values with a difference below 1 pixel (`STK-001`).
- **Interaction capability (accessibility):** 100 % of the values can be read by keyboard and in the table (`STK-004`, `STK-010`).
- **Flexibility (adaptability):** nothing leaves the chart at a width of 390 points (`STK-020`).

## Security and data

- **STK-030** Any finite, infinite or missing values SHALL be drawn or refused with an error, never stop the program.

Data: values, names and texts come from the host, stay in its memory and keep the host's class. No files, network,
processes or clock. No secrets, authentication or cryptography.

| Threat (STRIDE) | Answer |
|---|---|
| Spoofing, repudiation | Does not apply: the charts know no users and keep no record |
| Tampering | The host's data are only read; every change is made by a function that the host calls or by the user in the host's window |
| Information disclosure | The table and the description say what the chart shows and nothing else |
| Denial of service | The limits on samples and series of `core-charts` hold; stacking is linear in the samples |
| Elevation of privilege | Does not apply: nothing is executed; names are drawn as text |
