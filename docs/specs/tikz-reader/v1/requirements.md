# tikz-reader: requirements (feature, v1)

Normative, *EARS* style. IDs `TKZ-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Reading

- **TKZ-001** The reader SHALL take a picture, the paths of one without its environment, and a whole document. Of a document the first
  picture SHALL be drawn, with the styles, colors and macros that stand before it.
- **TKZ-002** What the catalog lists under `known` SHALL mean what the manual of PGF and TikZ says, apart from `differs`.
- **TKZ-003** IF a command, an option or a part of a path is not known, THEN it SHALL be left out and named with its place and the cause
  in words, and the rest SHALL be drawn. Of more than `left_out` such places the first ones SHALL be named.
- **TKZ-004** IF a bracket or an environment stays open, a path has no `;`, or nothing is left to draw, THEN the text SHALL be refused
  with the place and the cause.
- **TKZ-005** No text SHALL stop the application.
- **TKZ-006** IF a text is above a limit of `limits`, THEN it SHALL be refused. The limits for parts, work and points SHALL count what
  loops, macros and styles make of the text.
- **TKZ-007** The reader SHALL NOT read a file, open a connection or start a program, whatever the text says.

## Drawing

- **TKZ-010** Lines SHALL end at the outline of the nodes that they join, unless the code names an anchor.
- **TKZ-011** Colors SHALL become those of the theme, and the widths of lines its steps. Grounds SHALL be mixed as the code says;
  lines and texts SHALL keep their full color. Text on a
  filled node SHALL be readable in the light and in the dark.
- **TKZ-012** Formulas in texts SHALL be set as in the other drawings.
- **TKZ-013** Nodes with a text SHALL be parts of the drawing that keys and assistive technology reach.

## Aid while writing

- **TKZ-020** For the place of the caret the library SHALL offer commands, options, or the names of nodes that fit there.
- **TKZ-021** The help SHALL show the usual forms, each with an example that can be read.
- **TKZ-022** Every option, help and mistake SHALL have a German form in `DrawingMessages`.

## The gallery

- **TKZ-040** The page `tikz` SHALL draw five pictures from the code beside them, which can be changed and brought back.
- **TKZ-041** WHEN something was left out, the page SHALL name it below the code WHILE the drawing follows.
- **TKZ-042** At 360 points the code SHALL open with a button, and nothing SHALL be cut off.

## Quality

- **Reliability (fault tolerance):** 0 texts stop the application (`TKZ-005`, `TKZ-006`).
- **Interaction capability (learnability):** what is missing in a drawing is told, 0 parts are left out in silence (`TKZ-003`).

## Security and data

Texts may come from others. They are held in memory only and shown as plain text. Calculations are evaluated by the reader, never run as
code. *Denial of service:* length, depth, work, points and parts have limits (`TKZ-006`). *Disclosure:* the code cannot name a file that is
read (`TKZ-007`). No secrets, authentication or cryptography.
