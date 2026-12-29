# tree-table: requirements (feature, v1)

Normative, *EARS* style. IDs `TRT-NNN` are unique in this slug and never reused. Names, limits and keys are in
`interfaces.toml`, which prevails for them.

## Model

- **TRT-001** `RowSource::parent` SHALL name the row above a row. Rows below the same row SHALL be sorted among
  themselves, by the sort order of the arrangement.
- **TRT-002** A filter, a condition or a search SHALL keep each hit, every row above it and every row below it. A row
  that is kept only because of a hit below it SHALL be marked as context, and it SHALL NOT count as shown and SHALL NOT
  enter the totals.
- **TRT-003** A closed row SHALL hide every row below it. Rows that are kept only as context SHALL be open.
- **TRT-004** If a row names a row that does not exist, then the plan SHALL return `unknown_id`; if rows are above each
  other in a circle, `dependency_cycle` with their identities; if rows are deeper than `depth`, `limit_exceeded`.
- **TRT-005** Each row with others below it SHALL carry the aggregates of its columns over the rows below it that pass,
  and a row that has a value of its own SHALL show that value.

## View

- **TRT-010** Rows SHALL open and close by the sign, by the arrow keys and by Enter where the cell has no editor. Each
  step of the user SHALL emit one `ClosedRowsChanged` with all closed rows.
- **TRT-011** If the row of the cursor or of the open editor disappears because a row above it is closed, then the
  cursor SHALL go to that row and the editor SHALL close without a change. If at most one row was selected, that row
  SHALL be the selected one then; several selected rows SHALL stay selected, and the grid SHALL have no cursor.
- **TRT-012** Each row SHALL carry its depth and whether it is open for assistive technology.
- **TRT-013** Sorting, filtering and new data SHALL leave a closed row closed. A call of the host that closes or opens
  rows SHALL report nothing.

## Quality

- **Performance efficiency (time behaviour):** the plan of a tree takes no step back up more than once for each row
  (`TRT-001`).

## Security and data

The host gives the rows, and their data may come from anyone. *Denial of service:* the depth is limited and a circle
ends the plan with an error (`TRT-004`). *Information disclosure:* the errors name identities of rows, never content.
*Spoofing*, *repudiation* and *elevation of privilege* do not apply: the host acts on events in its own process. **Data
and class:** cell values of the host, in memory only; class set by the host. **Retention and deletion:** nothing is
stored. **Secrets, authentication, cryptography:** none.
