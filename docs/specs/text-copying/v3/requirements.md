# text-copying: requirements (feature, v3)

Normative, *EARS* style. IDs `TXC-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which prevails for
them.

## The library

- **TXC-001** The user SHALL be able to select a formula of its own as one sign, wherever they point at it. A copy SHALL be its source
  without the signs around it; in a document it SHALL be the source with `$$` on lines of their own.
- **TXC-002** WHERE the application makes a text with formulas selectable, a copy of it, whole or in part, SHALL hold each formula as it
  is written, with the signs around it, and a dollar sign that opens no formula with its backslash. A voice SHALL read what is
  drawn.
- **TXC-003** The user SHALL be able to select the lines of an algorithm together. A copy SHALL have one line for each, four spaces for
  each step of depth, formulas as they are written, and no line numbers. WHERE a comment stands below its line because the
  room is narrow, it SHALL be a line of its own with the same depth.
- **TXC-004** The user SHALL be able to select the words of a comment.
- **TXC-005** IF a text is drawn shorter than it is, THEN a copy SHALL hold all of it.
- **TXC-006** What is selected SHALL stand on the selection color of the theme, a formula over its whole height. WHERE a drawing
  knows only the color of its letters, it SHALL stand on a pale shade of that color.
- **TXC-007** A picture, an SVG and a PDF SHALL show what the window shows, never the source of a formula beside it.

- **TXC-008** The user SHALL be able to select what the views in `view_all` say in words of the application or of other people.
- **TXC-009** A label and its value in an approval, the name of a field and its values in the version history, and the lines of one access,
  notice, activity or task SHALL be selectable together.
- **TXC-011** A copy of a value in an approval SHALL be what the user reads, with the codes for signs that cannot be seen. WHERE a value is so
  much work that it is drawn in pieces, the copy MAY have a line break between two of them.
- **TXC-012** The user SHALL be able to select every text of the views in `view_all`, also labels in charts, maps and drawings, except
  the texts in `not_selected`.
- **TXC-013** A press on a text in a row, a card or a part of a drawing that can be pressed SHALL do there what it did before; a drag
  that moves something SHALL go on moving it. A text over a chart SHALL NOT keep the pointer from the chart: what
  the chart shows for the place under it stays.
- **TXC-014** WHEN the user selects cells of a table, a copy SHALL have a tab between cells and a new line for each row.
- **TXC-015** A copy of letters of a sequence SHALL have them as they are written, without anything between them.
- **TXC-016** A copy of moves of a chess game SHALL have the letters of PGN for the figures, whatever is drawn.
- **TXC-017** An edge of another color around letters SHALL NOT be a text to select.
- **TXC-018** A copy of several texts of a song SHALL have its lines with the chords in brackets where they begin, and a copy of a
  whole chemical formula its plain text.

## The gallery

- **TXC-010** The user SHALL be able to select every text on each page, except the texts in `not_selected`. A test SHALL go through
  all pages and name each other text that cannot be selected.

## Quality

- **Interaction capability (operability):** selecting works with the mouse, the keys and a finger, as in the other texts of Rune.
- **Interaction capability (accessibility):** a voice reads the same words as before.
- **Performance efficiency (time behaviour):** the limits of `math-typesetting` and `algorithms` hold as before.

## Security and data

Texts may come from others. A copy holds what the source says, and signs that cannot be seen are drawn as a code, as before. Nothing goes
to the clipboard unless the user asks for it. No secrets, authentication or cryptography.
