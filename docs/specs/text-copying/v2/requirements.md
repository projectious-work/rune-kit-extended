# text-copying: requirements (feature, v2)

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
- **TXC-006** What is selected SHALL stand on the selection color of the theme, a formula over its whole height.
- **TXC-007** A picture, an SVG and a PDF SHALL show what the window shows, never the source of a formula beside it.

- **TXC-008** The user SHALL be able to select what the views in `view_others` say in words of the application or of other people.
- **TXC-009** A label and its value in an approval, the name of a field and its values in the version history, and the lines of one access,
  notice, activity or task SHALL be selectable together.
- **TXC-011** A copy of a value in an approval SHALL be what the user reads, with the codes for signs that cannot be seen. WHERE a value is so
  much work that it is drawn in pieces, the copy MAY have a line break between two of them.

## The gallery

- **TXC-010** The user SHALL be able to select the title and the description of each page, the names of its examples, and the formulas
  and their sources on the page for formulas.

## Quality

- **Interaction capability (operability):** selecting works with the mouse, the keys and a finger, as in the other texts of Rune.
- **Interaction capability (accessibility):** a voice reads the same words as before.
- **Performance efficiency (time behaviour):** the limits of `math-typesetting` and `algorithms` hold as before.

## Security and data

Texts may come from others. A copy holds what the source says, and signs that cannot be seen are drawn as a code, as before. Nothing goes
to the clipboard unless the user asks for it. No secrets, authentication or cryptography.
