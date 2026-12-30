# pivot-tables: requirements (feature, v3)

Normative, *EARS* style. IDs `PVT-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Model

- **PVT-001** A pivot SHALL be computed from a `RowSource`, the columns of the host and a `PivotLayout`, without Rune.
- **PVT-002** A layout SHALL name the fields on rows, the fields on columns, the measures and the filters. A field
  SHALL stand at most once on rows and columns together; a measure (column and aggregate) at most once. An unknown
  column SHALL be refused with `unknown_id`, a repeated field, measure or row identity with `duplicate_id`, and an order by
  a measure that the layout does not have with `invalid_domain`.
- **PVT-003** Only rows that pass every filter SHALL count, with the rules of `data-grid` (`Filter::accepts`).
- **PVT-004** The members of a field SHALL be its different values as `CellValue::compare` tells them apart. Missing
  values SHALL form one member of their own.
- **PVT-005** Aggregates SHALL be count (of present values), sum, smallest, largest, mean and distinct count (of
  present values). Missing values SHALL be left out. Where an aggregate has no meaning, such as the sum of no number
  or of different sorts of numbers, its value SHALL be `Missing`. A value that is not a finite number cannot be a
  `CellValue`; the host gives `Missing` for it.
- **PVT-006** Sums of Integer and Decimal values SHALL be exact. A sum that does not fit SHALL be the error
  `overflow`, never a rounded or wrapped number.
- **PVT-007** Every subtotal and the grand total SHALL be computed from the rows of the source that they cover, so
  that a mean of a total is the mean of those values and a distinct count counts each value once.
- **PVT-008** A combination of row and column members without rows SHALL have no value, not zero.
- **PVT-009** Members SHALL be ordered within their parent by their value, or by the total of one measure; ascending or
  descending. Missing members and missing totals SHALL stay last. Equal totals SHALL be ordered by value.
- **PVT-010** Swapping the fields of rows and columns SHALL transpose the result.
- **PVT-011** `PivotLimits` SHALL bound the source rows, row headers, column headers, filled cells, fields per axis
  and measures. Above a limit the result SHALL be the error `limit_exceeded` with the name of the limit, and no
  pivot.
- **PVT-013** Checking a `PivotLayout` SHALL refuse one whose filters are above the limits of `view_config_limits` in `data-grid@v4`, with
  `limit_exceeded` and the name of the limit, and change nothing.
- **PVT-012** Computing SHALL take time proportional to n x (R + 1) x (C + 1) x M plus sorting, with n rows, R and C
  fields and M measures, and memory proportional to n x (R + 1) x (C + 1). It SHALL happen when the layout or the data
  change, never while drawing.

## View

- **PVT-020** The view SHALL show the row headers in one column per row field and the column headers in one line per
  column field, with a line of measures (`PVT-038`), the line and column of each node before those of its members and the
  grand total last. Both headers SHALL stay in place while the values scroll.
- **PVT-021** The view SHALL build only the cells and headers near the visible part.
- **PVT-022** The user SHALL fold and open a member that has members, by its header with pointer or keyboard. Each
  change SHALL emit `FoldChanged` once. A folded member SHALL stay folded after new data and other layouts that keep
  its path. Folding SHALL change no number.
- **PVT-023** The arrow keys, Home and End (with Ctrl or Cmd: the corners) and Page Up and Page Down SHALL move one
  cursor over values, row headers and column headers, scroll it into view and emit `CursorChanged` once when it moved.
- **PVT-024** Enter or a double press on a value, and Enter on a header without members, SHALL emit `Drill` once with
  the identities of the source rows behind it, its members and its measure. A combination without rows SHALL emit
  nothing.
- **PVT-025** The view SHALL be a `grid` for assistive technology with row and column counts and indices. The name of
  a value cell SHALL hold its row members, its column members, the measure and the value. A header SHALL name its
  member and say whether it is folded.
- **PVT-026** Ctrl or Cmd with C SHALL copy the shown pivot with its headers as tab-separated text, with formula
  neutralization; an empty combination SHALL be an empty field.
- **PVT-027** Every text SHALL come from `Messages`, every color from tokens or the Kit, every distance from the
  design layer.
- **PVT-028** Without a measure, without rows in the source or with filters that pass none, the view SHALL say so in
  place of the table.
- **PVT-029** If the texts of the headers, values and filters in view cost far more to lay out than their length, together or alone, by
  the measure `paragraph_effort` of `document-viewer@v3`, then the view and the field list SHALL show only the beginning of them and an
  ellipsis. The same SHALL hold above the density of `marks` in that contract. They SHALL show at most the first 1,000 characters of any text. The values SHALL stay whole.

## Field list

- **PVT-030** `PivotFields` SHALL list the fields on rows, on columns, the measures, the other columns of the host and
  the filters.
- **PVT-031** The user SHALL move a field between rows, columns, measures and the other columns, and earlier or later
  within its list, by a menu that the keyboard, touch and assistive technology reach and by dragging with the pointer, with the
  same result. The menu SHALL name each action in words, and an action that is not possible now SHALL stay visible and be disabled.
- **PVT-032** The user SHALL change the aggregate of a measure, the order of a field and remove a filter.
- **PVT-033** Each committed change SHALL emit `LayoutChanged` once with the new layout. A change that the model
  refuses SHALL change nothing, emit nothing and say why.
- **PVT-034** With the feature `serde` a `PivotLayout` SHALL be written and read in the form of `stored`. Reading a text
  with another `schema_version` SHALL fail with an error that names `unsupported_version` and that number, whatever its other fields.
  A `PivotLayout` whose `schema_version` the host set to another value SHALL be refused with `unsupported_version`. Filters
  of the host (`Custom`) are left out, as in `data-grid`.

- **PVT-035** Each measure SHALL show its function in words. A menu SHALL offer all functions by name and mark the present one. A
  function that another measure of the same column shows already SHALL be disabled.
- **PVT-036** After a choice in a menu the focus SHALL go to the menu button of the same field in its new place, and after Escape back to
  the button that opened the menu. The order of a field SHALL be chosen from a menu that names each order and marks the present one.
- **PVT-037** With `foldable` a button SHALL fold the lists away until only the button is left, and show them again. Each time
  `FieldsShown` SHALL be emitted once. The button SHALL keep the focus and tell assistive technology whether the lists are open.
- **PVT-038** The header of a measure SHALL show the name of its column and below it, smaller, the function. For assistive
  technology and in the copied text it SHALL be one name with both, such as "Amount, sum".
- **PVT-039** While a field is dragged, a card with its name SHALL float with the pointer, its line SHALL be faded, and every list that can
  take it SHALL stand out, most of all the one below the pointer. There a bar SHALL show the gap it would go into: above a line in its
  upper half, below it in its lower half. No line SHALL move before the drop. An empty list SHALL say that a field can be dropped there.
  Escape or a release outside the lists SHALL change nothing and leave no mark.

## Quality

- **Functional suitability (correctness):** sums of whole and decimal numbers are exact, with a difference of 0; a sum that
  does not fit is an error (`PVT-006`).
- **Performance efficiency (capacity):** 1,000,000 rows, 200,000 row headers and 2,000,000 cells are the limits; above them
  no pivot is computed (`PVT-011`). Only cells near the visible part are built (`PVT-021`).
- **Interaction capability (accessibility):** 100 % of the actions of the field list work without dragging (`PVT-031`).

## Security and data

The pivot holds values and row identities of the host in memory until it is replaced; nothing is stored or sent. A
drill gives the host identities of its own rows only. Copying is a user action and neutralizes formulas. The limits
(`PVT-011`, `PVT-013`) and the shortened texts (`PVT-029`) keep large or hostile data from freezing the window. A stored layout is untrusted input: it is checked
like any other layout.
