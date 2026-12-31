# data-grid: requirements (feature, v4)

Normative, *EARS* style. IDs `DGR-NNN` are unique in this slug and never reused. Names, order and formats are in
`interfaces.toml`, which prevails for them.

## Values and calculations

- **DGR-001** `CellValue` SHALL have the variants of `cell_value`. Creating a Decimal or Finite outside its range SHALL
  return the error named there.
- **DGR-002** Values SHALL be ordered as `order` says. Sorting by several columns SHALL use the later ones for ties and
  SHALL be stable.
- **DGR-003** Integer and Decimal SHALL be compared and summed without binary floating point. If a sum does not
  fit, then the plan SHALL return `overflow`.
- **DGR-004** Filters and search SHALL combine as `view_config.combination`. A missing value SHALL match only `Missing`
  and a list that contains it.
- **DGR-005** `plan` SHALL give the rows after filter, group and sort. Each group SHALL carry its count and the
  aggregates of the columns.
- **DGR-010** A provider SHALL get the condition with each query. A grid whose provider cannot filter SHALL drop it from the arrangement.
- **DGR-006** `facets` SHALL give each value of a column with its count as `row_plan.facets` says.
- **DGR-007** If an identity of rows or columns occurs twice, then `plan` SHALL return `duplicate_id`; if the
  configuration names a column that does not exist, `unknown_id`.
- **DGR-008** Applying an answer whose request identity is not current SHALL return `Stale` and change nothing.
- **DGR-009** Where the feature `serde` is enabled, `ViewConfig` SHALL be stored and read, also one that `data-grid@v2` or `data-grid@v3` stored; reading an unknown
  `schema_version` SHALL fail with an error that names `unsupported_version` and that number, and leave the state
  unchanged. `Custom` filters are not stored.
  A stored width outside `column_widths` SHALL become the nearest one inside.
- **DGR-011** Checking a `ViewConfig` SHALL refuse one above the limits of `view_config_limits` with `limit_exceeded` and the name of the
  limit, and leave the state unchanged.

## Delimited text

- **DGR-020** Export SHALL write as `delimited_text` of the architecture, with exact decimals.
- **DGR-021** Text that begins with a trigger of `policy.formula_triggers`, or with a full-width `=`, `+`, `-` or `@`, SHALL be prefixed unless the
  host turns it off. White space, quotes and the characters of `[unseen]` in `action-approval@v2` before the trigger SHALL NOT count, except before CR. Numbers SHALL NOT be prefixed.
- **DGR-022** Reading SHALL check `bytes` before it parses and `cells` while it parses, and return `limit_exceeded`.
- **DGR-023** Text written without neutralization and read again SHALL give the same fields.
- **DGR-024** Unless the host turns neutralization off, text written as CSV SHALL also get the prefix after each semicolon, CR and LF
  inside it where a trigger of `policy.formula_triggers` follows, found as in `DGR-021`; CR and LF themselves only end a part there.

## View

- **DGR-030** The number of built rows and cells SHALL depend on the visible area only, in both directions.
- **DGR-031** Selection SHALL hold row identities and survive sort, filter and replaced data; identities that no
  longer exist SHALL be dropped when the host replaces the data, except with a data provider, where a row that is not
  there may still exist.
- **DGR-032** The user SHALL be able to sort by one or several columns, and to show, hide, move, freeze and resize
  columns, by pointer and by keyboard. Each completed change SHALL emit `ConfigChanged` once.
- **DGR-033** A committed edit SHALL emit `Edited` with one change, a paste `Edited` with all its changes. Text that
  the editor cannot read SHALL show an error and emit nothing. An entry that the user did not change is no edit.
  `before` SHALL be the value that the editor was opened on, also for an editor of the host, even where the host has
  stored another value since, so that the host can refuse the proposal. A value that equals it is no edit.
  A press beside the editor SHALL commit an entry that can be read, and SHALL otherwise keep the editor, its error and
  the cursor where they are. An editor of the host has no entry that the grid knows: selecting another row closes it
  without a change.
- **DGR-034** If a paste does not fit the target cells or contains a value that a column cannot read, then nothing SHALL
  be emitted and the error SHALL be shown.
- **DGR-035** The grid SHALL draw the host's values only. Rows that the host marks as pending SHALL show a sign.
- **DGR-036** The host SHALL be able to supply cell renderers, editors and formatters.
- **DGR-037** While rows of the visible area are not loaded, the grid SHALL emit one `RowsNeeded` for them, and `Cancelled`
  when a newer request replaces it.
- **DGR-038** Loading, empty, no-result and failed data SHALL show the presets of `navigation-and-states`.
- **DGR-039** Keys and roles SHALL be those of `data_grid`.
- **DGR-040** Each change of the selection by the user SHALL emit one `SelectionChanged` with the new selection.
- **DGR-042** The host SHALL be able to select one shown row and to empty the selection, by identity, without an
  event. An unknown row SHALL change nothing. The user SHALL be able to empty the selection by keyboard.
- **DGR-044** Numbers SHALL stand at the end of their cell, also in a column without an editor.
- **DGR-045** A grid whose host uses none of the additions of `added_types`, `tree-table`, `detail-rows`, `range-entry` and
  `grid-formats` SHALL look and work as in `data-grid@v3`, except for `DGR-044`, `DGR-046`, `DGR-047`,
  `DGR-048` and `DGR-051`.
- **DGR-046** Where the host formats no value, the grid and the pivot SHALL write values for people, in the language of the texts:
  "Yes" and "No" for Boolean values, numbers with groups, and days with the name of their month. A whole number SHALL get groups from
  five digits on, because one with four can be a year; sums, means, counts and numbers with decimal places
  from four digits on. Editors, copies, paste, exports, the search and stored arrangements SHALL keep the exact text.
- **DGR-047** A row that is not loaded SHALL say so once, in its first visible column, and show calm bars in the others. A row that is
  still loading SHALL show bars only and be named once for screen readers.
- **DGR-048** Totals SHALL stand on a light ground, parted by a line from the rows. Titles of groups SHALL have the same ground.
- **DGR-051** While every visible column has the width that the host gave it and all of them together are narrower than the grid,
  they SHALL share the rest of the width in proportion to their widths. As soon as the user changes a width or the host sets
  another arrangement with own widths, each column SHALL have exactly its width. A stored arrangement SHALL NOT contain the
  shared widths before the user has changed one.
- **DGR-041** Paste SHALL work wherever the grid stands in a window. For a paste that does not come as a key, the grid
  SHALL offer the root's handler a call that takes the text only while the focus is in the grid.
- **DGR-043** If laying out the text of a cell costs far more than its length, by the measure `paragraph_effort` of
  `document-viewer@v3`, then the cell SHALL show the first 1,000 characters and an ellipsis. The value SHALL stay whole. The same
  SHALL hold for such texts that exceed the measure together with the other cells in view.
- **DGR-049** A cell SHALL lay out only the letters that have a place in its width, and SHALL look as if it held them all, except for
  marks without a letter of their script. Its hint SHALL show at most the first 1,000 characters. Its name for assistive technology
  SHALL be the whole text, unless `DGR-043` applies. A total, a filter or the head of a
  group SHALL show at most 1,000 characters.
- **DGR-050** If the cells in view hold more marks on letters than `marks` of `document-viewer@v3` allows, then the
  further ones SHALL show the text up to the fourth such mark, in a wide cell up to one mark for every three letters that
  have a place in it, and an ellipsis. The same SHALL hold for rare and invisible characters that cost as much, and for cells that
  exceed the measure of `DGR-043` only together. A vowel sign that Unicode takes apart SHALL count once for each part.

## Quality

- **Performance efficiency (time behaviour):** the number of built rows depends on the visible area only (`DGR-030`): 100,000 rows
  build no more elements than 1,000.
- **Security (integrity):** 0 parts of a text begin like a formula in 5,000 random rows, read with commas or semicolons (`DGR-024`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** pasted text and host data may come from anyone. *Tampering:*
a paste is checked whole and only proposed (`DGR-034`); exported text is neutralized (`DGR-021`, `DGR-024`). *Denial of service:*
limits apply before parsing (`DGR-022`), widths, filters and texts of a stored arrangement are bounded (`DGR-009`, `DGR-011`), the host limits the
size of the text it reads an arrangement from, drawing depends on the visible area (`DGR-030`), and a cell shows a slow text in part (`DGR-043`). *Information
disclosure:* errors name positions and limits, never cell content (`RKA-060`). *Spoofing*, *repudiation* and
*elevation of privilege* do not apply: the host acts on events in its own process.

**Data and class:** cell values of the host, in memory only; class set by the host. Copy puts the selected cells on
the clipboard when the user asks for it. **Retention and deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
