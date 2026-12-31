# narrow-layouts: requirements (feature, v1)

Normative, *EARS* style. IDs `NAR-NNN` are unique in this slug and never reused. Names and values are in `interfaces.toml`, which
prevails for them. "Narrow" means that the component gets less width than the first breakpoint of the design layer.

## Cards

- **NAR-001** Where a grid has `cards(true)` and is narrow, it SHALL show each row as a card below the other: the value of the first shown
  column as its title, and each other shown column on a line with its title and value. Hidden columns SHALL NOT appear.
- **NAR-002** When the grid is wide again, or `cards` is off, it SHALL show the table. The change SHALL keep selection, order, filters,
  groups, an unfinished edit and the state of the host, and SHALL send no event.
- **NAR-003** A card SHALL be selected, and its values edited, as a row and its cells are, with the same events: a tap selects, a second one
  on a value edits it, and the keys go from value to value and from card to card. With touch controls, a card whose values can be
  changed SHALL have one button "Edit". Until it is pressed, the lines of the card SHALL stand as close as in a card without editors;
  after that, each value that can be changed SHALL be a target of `size.touch` that opens its editor with one tap, until "Done".
- **NAR-004** Above the cards there SHALL be a control for the order that names the first sorted column and offers each column that the user
  may sort. It SHALL change the same order as the head of the table.
- **NAR-005** Groups SHALL show their title, number and sums above their cards and fold as in the table.
- **NAR-006** Where the grid has boxes to select several rows, each card SHALL have one, and one above the cards SHALL select all that are shown.
- **NAR-007** Rows below a row SHALL stand below its card, moved in for each level up to `deepest`. A row that opens to details SHALL
  show them inside its card, and their text SHALL wrap.

## Pivot table

- **NAR-008** Where a pivot table has `shared_rows(true)` and is narrow, its row fields SHALL share one column whose title names them all, and each
  level SHALL stand further in than the one above it. Cursor, folding, order and events SHALL be those of the wide table. Everywhere else
  each row field SHALL keep its own column (`pivot-tables@v3`, `PVT-020`).

## Dashboard

- **NAR-010** Where a dashboard has `stacked(height)` and is narrow, its panels SHALL stand below each other, each `height` points high, and
  the dashboard SHALL scroll.
- **NAR-011** Their order SHALL be that of the layout, from left to right and from top to bottom. The layout SHALL not change by that, and
  nothing SHALL be reported.
- **NAR-012** Each panel in the stack SHALL have a button that folds it to its title and opens it again. A folded panel SHALL stay folded
  while the dashboard is narrow.
- **NAR-013** Filling the dashboard with a panel and closing a panel SHALL work in the stack as beside each other, with the same events.

## Toolbar

- **NAR-020** A `FoldedToolbar` SHALL show its items in one line, in the order in which the host adds them. Items without room SHALL stand in the
  menu of a button at its end. The items with the lowest rank SHALL go first, of the same rank the last one.
- **NAR-021** While all items have room there SHALL be no such button. The line SHALL never wrap and never be cut off.
- **NAR-022** An item in the menu SHALL say its name and state, and report the same as its button.
- **NAR-023** An item with `in_menu` SHALL stand in the menu at every width, and one with a `shortcut` SHALL show its keys there. A note SHALL
  show quiet text in the line, tell assistive technology each change, and be left out where it has no room.

## For all

- **NAR-030** Texts SHALL come from `MobileMessages`. Each control SHALL have a name and role, be usable by keyboard, and be at least
  `size.touch` high and wide where the kit has touch controls.

## Quality

- **Performance efficiency (capacity):** a grid with 10,000 rows builds only the cards in view and a few beside them, as the table does.
- **Interaction capability (accessibility):** no component needs scrolling in two directions at a width of 390 points (WCAG 2.2, 1.4.10).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the same rows, layouts and items of the host as in the wide layouts, with the same
limits. No new surface.

**Data and class:** those of the host, only shown. **Retention and deletion:** nothing is stored. **Secrets, authentication,
cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
