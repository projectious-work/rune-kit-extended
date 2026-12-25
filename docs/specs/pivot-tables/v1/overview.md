# pivot-tables: overview (feature, v1)

Non-normative. Requirements (`PVT-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users arrange the fields of the host's rows on rows, columns and values, read totals on every level and drill into
a total (`F-25`).

## Scope and non-goals

Beside the data grid, under the Cargo feature `data-grid`: a model without Rune (`model.grid`), a view and a field
list (`view.grid`). It uses the rows, columns, values and filters of `data-grid@v1` unchanged.

**Non-goals:** calculated fields, percentages of totals, date buckets (month, quarter; the host adds such a column),
a choice of filter values in the field list, export to a file, rows from a provider, pivot charts.

## Success criteria

- Every total on the gallery page equals the total of the same rows computed independently in the tests.
- A user builds "amount per city and customer, paid or not" on the gallery page without instructions.
- Opening a total shows exactly the rows it was computed from (journey J3).

## Assumptions and dependencies

- `data-grid` is frozen and built; rows, columns, values and filters are its own.
- All rows are in memory; rows from a provider cannot be totalled.
- The Cargo feature `data-grid` is on.

## Decisions and alternatives

- **Every number is computed from the rows.** A total never adds or averages the numbers below it.
- **One axis, one rule.** Rows and columns are two trees of values with the total of a node on the node itself, so
  that swapping them transposes the result.
- **A node's line comes before its members**, as a group row of the grid does; the grand total comes last.
- **Folding hides members, never numbers**: a folded node already shows its total.
- **Empty is not zero.** A combination without rows shows nothing.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| `Aggregate` of the grid has no distinct count, and adding a variant would break `data-grid@v1`. | Keep `PivotAggregate` of its own |
| Means are floating numbers with many digits. | Show at most 2 decimals; a host that wants other text uses `format` |
| Subtotals before or after their members? | Before, as the group rows of the grid; no option in v1 |
| Should subtotals or grand totals be switched off? | Not in v1 |
| Should folded members be stored with the layout? | No, as `grid-analysis` G3; the host can read and set them |
| Filters can be set by the host and removed by the user; choosing values is not offered. | Add with a `FilterBar` for pivots in v2 |

## Risks

| Risk | Level | Response |
|---|---|---|
| Computing many rows with many fields takes noticeable time while the window waits | medium | The limits bound the size; the work happens only when data or arrangement change |
| Users expect percentages or months and do not find them | low | Named as non-goals; the host can add a column for the month |
| Rounded means are taken for exact values | low | Stated in this version; `format` lets a host show more places |

## Open points

None. The questions of the draft are settled above.

## Release and rollback

Hosts have to do nothing: the component is new and is used only where a host asks for it. It is taken back by a release without it; no stored data depend on it. An arrangement that a host has stored
carries a version number, so that a later release can refuse or convert it.
