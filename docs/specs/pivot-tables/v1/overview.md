# pivot-tables: overview (feature, v1)

Non-normative. Requirements (`PVT-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users arrange the fields of the host's rows on rows, columns and values, read totals on every level and drill into
a total (`F-25`).

## Scope

Beside the data grid, under the Cargo feature `data-grid`: a model without Rune (`model.grid`), a view and a field
list (`view.grid`). It uses the rows, columns, values and filters of `data-grid@v1` unchanged.

Not in scope: calculated fields, percentages of totals, date buckets (month, quarter; the host adds such a column),
a choice of filter values in the field list, export to a file, rows from a provider, pivot charts.

## Design notes

- **Every number is computed from the rows.** A total never adds or averages the numbers below it.
- **One axis, one rule.** Rows and columns are two trees of values with the total of a node on the node itself, so
  that swapping them transposes the result.
- **A node's line comes before its members**, as a group row of the grid does; the grand total comes last.
- **Folding hides members, never numbers**: a folded node already shows its total.
- **Empty is not zero.** A combination without rows shows nothing.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| P1 | `Aggregate` of the grid has no distinct count, and adding a variant would break `data-grid@v1`. | Keep `PivotAggregate` of its own |
| P2 | Means are floating numbers with many digits. | Show at most 2 decimals; a host that wants other text uses `format` |
| P3 | Subtotals before or after their members? | Before, as the group rows of the grid; no option in v1 |
| P4 | Should subtotals or grand totals be switched off? | Not in v1 |
| P5 | Should folded members be stored with the layout? | No, as `grid-analysis` G3; the host can read and set them |
| P6 | Filters can be set by the host and removed by the user; choosing values is not offered. | Add with a `FilterBar` for pivots in v2 |
