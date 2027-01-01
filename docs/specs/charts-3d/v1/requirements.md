# charts-3d: requirements (feature, v1)

Normative, *EARS* style. IDs `CTD-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Data

- **CTD-001** A reading SHALL give the values of the data at the nearest point, not the place in the picture.
- **CTD-002** Points that are not finite or lie outside a fixed range SHALL NOT show, and the chart SHALL still count
  and list them. A surface SHALL leave a hole for a missing height.
- **CTD-003** Places that do not rise, a number of heights that does not fit, a range that ends before it starts or is not
  finite, an axis without a range and a finite value, and more than `MAX_VALUES` values SHALL be refused. WHERE a range
  holds one value only, that value SHALL stand in the middle of its axis.
- **CTD-004** Numbers SHALL be written with as many decimals as the steps of the axis need, unless the host writes
  them.

## View

- **CTD-010** The chart SHALL show axes with names and numbers, and a legend: lowest and highest value for a surface
  and for points of one series, the names of the series for points of several.
- **CTD-011** WHEN the user presses a place or chooses a line of the list, the value SHALL be marked by a ring and
  written below the chart. The list SHALL hold every value with a head line and SHALL be used by keys as in `SCV-032`.
- **CTD-012** `scene-gallery` SHALL show both kinds in light and dark and at a width of 390 points.

## Quality

- **Interaction capability (accessibility):** every value can be read without a pointer (`CTD-011`).
- **Performance efficiency (capacity):** 1,000,000 values (`CTD-003`). Their speed is not measured: `scene-trial` plays a surface
  with about 1,000,000 triangles, which are about 500,000 values, and 100,000 points, both without axes and list.

## Security and data

Values are data of the host; they stay in memory. *Denial of service:* `CTD-003`. No secrets, no network, no files.
