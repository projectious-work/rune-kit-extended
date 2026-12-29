# charts-3d: requirements (feature, v1)

Normative, *EARS* style. IDs `CHT-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Data

- **CHT-001** A reading SHALL give the values of the data at the nearest point, not the place in the picture.
- **CHT-002** Points that are not finite or lie outside a fixed range SHALL NOT show, and the chart SHALL still count
  and list them. A surface SHALL leave a hole for a missing height.
- **CHT-003** Places that do not rise, a number of heights that does not fit, empty ranges and more than `MAX_VALUES`
  values SHALL be refused.
- **CHT-004** Numbers SHALL be written with as many decimals as the steps of the axis need, unless the host writes
  them.

## View

- **CHT-010** The chart SHALL show axes with names and numbers, and a legend: lowest and highest value for a surface,
  series for points.
- **CHT-011** WHEN the user presses a place or chooses a line of the list, the value SHALL be marked by a ring and
  written below the chart. The list SHALL hold every value with a head line and SHALL be used by keys as in `SCV-032`.
- **CHT-012** `scene-gallery` SHALL show both kinds in light and dark and at a width of 390 points.

## Quality

- **Interaction capability (accessibility):** every value can be read without a pointer (`CHT-011`).
- **Performance efficiency (capacity):** 1,000,000 values (`CHT-003`); their speed is part of `scene-trial`.

## Security and data

Values are data of the host; they stay in memory. *Denial of service:* `CHT-003`. No secrets, no network, no files.
