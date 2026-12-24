# grid-analysis: requirements (feature, v1)

Normative, *EARS* style. IDs `GRA-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Folding groups

- **GRA-001** A group SHALL be identified by the columns and values of it and of its outer groups. Values that the
  plan groups together SHALL give one identity.
- **GRA-002** While a group is folded, the grid SHALL show its row and none of its rows or inner groups. It SHALL
  stay folded after sorting, filtering and new data.
- **GRA-003** The user SHALL fold and open a group with its chevron, and with Left, Right or Enter on its row. Each
  change SHALL emit `CollapsedChanged` once.
- **GRA-004** Folding SHALL change no count, aggregate, total or export, and SHALL keep the selection.
- **GRA-005** While rows are folded away, a paste SHALL fill shown rows only.

## Grouping

- **GRA-010** The column manager SHALL add a column as a group level, remove it and move it to an outer or inner
  level, by pointer and keyboard. Each change SHALL emit `ConfigChanged` once.
- **GRA-011** Where a provider gives the rows, the grid SHALL offer no grouping and show no totals.

## Totals

- **GRA-020** While a shown column has an aggregate, the grid SHALL show below the table, also while the rows
  scroll, for each such column its title, the name of the aggregate and the value over all rows that pass the filters.
- **GRA-021** The host SHALL be able to turn the totals off.

## Undo and redo

- **GRA-030** `EditHistory` SHALL record each list of changes that the host accepted as one step, and drop the redo
  steps when it does.
- **GRA-031** It SHALL keep at most its limit of steps and drop the oldest.
- **GRA-032** `undo` SHALL give the reverse changes of the latest step, `redo` the changes of the latest undone step,
  as a proposal. Proposing SHALL change no history.
- **GRA-033** If a cell of the step no longer holds the value that the step left there, or its row is not there, then
  there SHALL be no proposal; the answer SHALL name each such cell. The host can drop that step.
- **GRA-034** Accepting a proposal SHALL move its step to the other list. A proposal that is no longer the latest
  SHALL be `Stale` and change nothing.
- **GRA-035** The grid SHALL emit `Undo` for Ctrl or Cmd with Z, and `Redo` with Shift as well or with Ctrl+Y,
  while no editor is open.

## Security and data

The history holds cell values of the host in memory until it is dropped; nothing is stored or sent. Its length is
limited (`GRA-031`). An undo is checked against the present values (`GRA-033`) and only proposed, so it cannot
silently overwrite later work. Errors and conflicts stay inside the host process.
