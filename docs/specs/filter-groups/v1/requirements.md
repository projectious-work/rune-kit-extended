# filter-groups: requirements (feature, v1)

Normative, *EARS* style. IDs `FLG-NNN` are unique in this slug and never reused. Names, limits and keys are in
`interfaces.toml`, which prevails for them.

## Model

- **FLG-001** `ConditionGroup` SHALL join its parts by and (`All`) or or (`Any`), and SHALL hold beside `filters` and
  `search` of the arrangement.
- **FLG-002** A group without a test SHALL have no say, neither yes nor no.
- **FLG-003** `IsNot` and `NotContains` SHALL be the exact opposites of `Is` and `Contains`, for a missing value too.
- **FLG-004** If a condition has more parts than `tests` or is deeper than `depth`, then the arrangement SHALL be
  refused with `limit_exceeded`.
- **FLG-005** `ViewConfig::fitted` SHALL leave out what names a column that is not there, and groups that are empty
  then, and SHALL say so.

## Controls

- **FLG-010** `FilterBuilder` SHALL show every condition of the arrangement, also one that was set elsewhere, and SHALL
  write back an untouched one unchanged.
- **FLG-011** A condition without a value, or with one that its column cannot read, SHALL have no effect and SHALL say
  so. Another column SHALL keep the comparison and the value where it has them.
- **FLG-012** The comparisons SHALL follow what the column holds: its editor, or else its first values.
- **FLG-013** The condition SHALL be shown as a sentence, with brackets where and and or meet.
- **FLG-020** Each complete condition SHALL say how many rows it leaves by itself, and the controls how many rows are
  shown, unless a provider gives the rows or `counted` is exceeded.
- **FLG-021** Conditions and groups SHALL be added and removed by keyboard and pointer, and the focus SHALL stay in the
  controls. Each completed change SHALL emit `ConfigChanged` once.
- **FLG-023** At a width of 390 points no control SHALL be cut off, and on touch each SHALL have the size `touch` of the
  design layer.

## Quality

- **Performance efficiency (time behaviour):** counts are read once for each plan, not in each frame (`FLG-020`).
- **Interaction capability (accessibility):** 0 steps need a pointer (`FLG-021`).

## Security and data

Values that the user types stay text until the column reads them. A stored condition may come from anyone. *Denial of
service:* size and depth are limited before the rows are read (`FLG-004`). *Tampering:* a stored condition can only name
columns of the grid. *Information disclosure:* errors name limits, never values. *Spoofing*, *repudiation* and
*elevation of privilege* do not apply: the host acts on events in its own process. **Data and class:** cell values of
the host, in memory only; class set by the host. **Retention and deletion:** nothing is stored. **Secrets,
authentication, cryptography:** none.
