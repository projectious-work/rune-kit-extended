# chart-from-cells: requirements (feature, v1)

Normative, *EARS* style. IDs `CFC-NNN` are unique in this slug and never reused. Names, limits and keys are in
`interfaces.toml`, which prevails for them.

## Model

- **CFC-001** Columns whose cells are all numbers or empty SHALL become series, and the first other column SHALL name
  the rows. Further columns SHALL be named as left out.
- **CFC-002** Without such a column the rows SHALL be named by the first column of the grid, or numbered if that holds
  numbers.
- **CFC-003** Without numbers, or with more rows than `rows` or series than `series`, there SHALL be no chart, and the
  reason SHALL be shown.
- **CFC-004** A single row with several numbers SHALL be one series over its columns.

## View

- **CFC-010** If the host listens for charts, then the bar of a block SHALL offer one and give a checked `ChartSpec` of
  bars with a title and the names of its axes to the host. Without the feature `charts-core` or such a host it SHALL
  offer none.

## Quality

- **Functional suitability (correctness):** each bar has the value of its cell (`CFC-001`).

## Security and data

The chart holds what the cells hold. *Denial of service:* rows and series are limited (`CFC-003`). *Information
disclosure:* the refusals name no value. *Spoofing*, *repudiation* and *elevation of privilege* do not apply: the host
acts on events in its own process. **Data and class:** cell values of the host, in memory only; class set by the host.
**Retention and deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.
