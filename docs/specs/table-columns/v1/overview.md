# table-columns: overview (feature, v1)

Non-normative. Requirements (`TCW-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Every table can be read, whatever its texts are, and the user decides how wide its columns are (F-154). In the tables in the place of a
chart a long name ran into the number beside it, and only the data grid let the user change a column.

## Scope and non-goals

1. **Tables of charts and maps:** all kinds of charts, treemaps, flows and maps.
2. **Plans:** the columns of the plan; the names in roadmap, resources, capacity, bookings and portfolio; the table of the capacity;
   scenarios side by side.
3. **Pivot tables:** the fields of the rows and each column of values.
4. **Files and documents:** the list of files, and the tables of the block editor.
5. **Small tables:** a sign at the edge where more is hidden, and a search field that fits on a phone.
6. **Gallery:** a table of values beside its chart.

The data grid, the canvas and the boxes of entities had such edges before.

**Non-goals:** storing the widths; columns of days and weeks, which are an axis; the log and lists without titles; tables in documents
that are only read, whose texts wrap.

## Success criteria

- On every page of the gallery, at three widths, no text stands over another one.
- In each kind of table a column follows the pointer and the keys.

## Assumptions and dependencies

- Dragging, the focus and the words of the edge come from Rune, as in the data grid.

## Decisions and alternatives

- **Texts are shortened, not wrapped.** Rows of one height let a table of many thousand rows scroll at once. In the tables of the block
  editor texts wrap as before, because there people write.
- **The other columns keep their width** while one changes, as in the data grid (`DGR-051`). The table then scrolls sideways.
- **Where something has to fill the view, one side gives what the other takes:** the names beside an axis, and the list of files.
- **What the user chose gives way in a window that got too narrow for it,** and comes back in a wider one.
- **The widths of a pivot belong to its members.** A column keeps its width while others are folded or come and go.
- **The widths of a table in the block editor belong to the view.** Markdown has no place for them.

## Risks

| Risk | Level | Response |
|---|---|---|
| The edge takes a press that was meant for the title | low | It is a few points wide at the end of the title, and wider only for a finger |

## Open points

None.

## Release and rollback

Additive. It is taken back by a release without it.
