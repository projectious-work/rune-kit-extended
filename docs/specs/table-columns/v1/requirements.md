# table-columns: requirements (feature, v1)

Normative, *EARS* style. IDs `TCW-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which prevails for
them.

## Texts in cells

- **TCW-001** A text in a cell SHALL NOT be drawn beyond the cell. IF it is wider, THEN it SHALL end with "…", or wrap where the rows of
  the table grow with their texts.
- **TCW-002** IF a cell of the table in the place of a chart or map shows a shortened text, THEN the whole text SHALL show when a pointer
  rests on it, and assistive technology SHALL always get the whole text.
- **TCW-003** Until the user changes a width, each column of such a table SHALL have room for its title and the first values, up to a
  limit, and the columns SHALL share what is left. WHERE they have no room together, the table SHALL scroll sideways.
- **TCW-004** WHILE rows or columns of a table in the place of a chart, or of a table of values beside one, are hidden beyond an edge, that
  edge SHALL fade.
- **TCW-005** The search field of a data grid SHALL NOT be wider than the room that it has.

## Widths

- **TCW-010** The user SHALL be able to change the width of a column at the edge at the end of its title, by dragging it with a pointer
  or a finger. The column SHALL follow while they drag, and a drag that is cancelled SHALL give back the width from before.
- **TCW-011** WHEN the user presses the edge twice, the column SHALL get back the width that the view gives it.
- **TCW-012** The edge SHALL take the focus. WHILE it has the focus, Left and Right SHALL move it by 16 points, with Shift by 64, Home
  SHALL give the least width, and Enter the one of `TCW-011`. In a layout from right to left the arrows SHALL be mirrored.
- **TCW-013** Assistive technology SHALL get the edge as a separator with the title of its column, its width and its range.
- **TCW-014** WHILE one column changes, the others SHALL keep their widths. Names beside an axis and the columns of the list of files
  SHALL take from what stands beside them, so that both fill the view.
- **TCW-015** IF the view gets too narrow for a width that the user chose beside an axis, THEN the axis SHALL keep a least room.
- **TCW-016** A picture of a view, such as a story or an export, SHALL NOT react to an edge.

## Tables

- **TCW-020** These SHALL have such edges: the tables in the place of charts, treemaps, flows and maps; the columns of the Gantt view; the
  names of roadmap, resources, capacity, bookings and portfolio; the table of a capacity view; the scenarios of a portfolio side by
  side; the row fields and the values of a pivot; the list of files; the tables of the block editor.
- **TCW-021** A column of values of a pivot SHALL keep its width while members are folded and rows change, until other measures are
  chosen.
- **TCW-022** In the gallery a table of values SHALL stand below its chart where both have no room beside each other.

## Quality

- **Interaction capability (operability):** mouse, finger and keys change a width.
- **Interaction capability (accessibility):** the edge has a name, a value and a visible focus.
- **Performance efficiency (time behaviour):** only the rows and columns in view are built, as before; the limits for texts of others
  hold in every cell.

## Security and data

Texts may come from others. Their limits hold before they are measured, also for the widths. No secrets, authentication or cryptography.
