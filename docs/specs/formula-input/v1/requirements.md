# formula-input: requirements (feature, v1)

Normative, *EARS* style. IDs `FOI-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Text and preview

- **FOI-001** WHEN the user changes the text, the input SHALL read it, report `Changed` and show the formula in the
  next frame. Enter SHALL report `Submitted`, Shift+Enter SHALL begin a new line, Escape SHALL report `Cancelled`.
- **FOI-002** An empty text SHALL be no mistake. The preview SHALL say then that the formula appears there.
- **FOI-003** The preview SHALL show a box in each empty group. An empty group before an index, as in `{}^{14}C`,
  SHALL stay empty. The box SHALL NOT come into the text.

## Mistakes

- **FOI-010** IF the text cannot be read, THEN the input SHALL mark the place in the text by color and underline, say
  in words what is wrong, and give no formula. A mistake at the end SHALL be marked at the last character.
- **FOI-011** While there is a mistake the preview SHALL keep the last formula without one, in a quieter color. The
  parts of the input SHALL keep their places when a mistake of one line comes or goes.

## Toolbar

- **FOI-020** A button SHALL put its sign in place of the selection, as one step of undo. A structure SHALL take the
  selection in. The caret SHALL go to the first empty group, or behind the sign.
- **FOI-021** A caret within a command SHALL count as behind it. A selection that holds only a part of a group SHALL
  NOT be replaced. Between a command and a letter there SHALL be a space. A structure
  behind `^` or `_` SHALL stand in a group.
- **FOI-022** The toolbar SHALL offer structures, Greek letters, operators and relations, and arrows with logic, one
  group at a time.
- **FOI-023** Tab and Shift+Tab SHALL go to the next empty group and the one before. Without one they SHALL move the
  focus.

## Limits

- **FOI-030** IF the host opens a text above `formula_bytes`, THEN this SHALL give `limit_exceeded` and change nothing.
  Typing above the limit SHALL do nothing.
- **FOI-031** Without a handler, or if the host says so, the input SHALL take nothing and show no toolbar.

## Look and use

- **FOI-040** Every button SHALL have a name and work with the keyboard. The toolbar SHALL be one stop of the Tab key.
  On touch, each button SHALL be at least 44 points wide and high. At 360 points nothing SHALL be cut off.
- **FOI-041** After a press with a pointer, or if a group is to be filled, the focus SHALL be in the field.
- **FOI-042** Distances, type and colors SHALL come from the design layer; every text from `MathInputMessages`.

## Editors

- **FOI-050** The button of an editor SHALL open the input in a box and write the formula as `$…$` in the line or as a
  paragraph `$$`, formula, `$$`, as one step of undo. A blank line SHALL be left out. What such signs cannot hold SHALL
  become a code block of the language `math`. Beside a letter, a digit, a
  dollar sign or a backslash the formula SHALL get a space.
- **FOI-051** WHEN the caret is in a formula, the box SHALL open that formula and change it in place. Selected words
  SHALL be the start of a new formula.
- **FOI-052** In code other than a code block of the language `math` the button SHALL be disabled. Escape SHALL close the box and leave the document as it was.
- **FOI-053** IF the document changed under the open box, THEN the formula SHALL be inserted at the caret, or below
  the block of a formula, and replace nothing.
- **FOI-054** In the block editor a formula of its own SHALL be a block `BlockKind::Formula`, below the table if the caret is
  in a cell. The button SHALL open such a block in the box, and SHALL make it a sentence if the user chooses the line.

## Quality

- **Interaction capability (accessibility):** 0 actions need a pointer (`FOI-040`).
- **Reliability (fault tolerance):** 0 texts and selections stop the application (`FOI-021`, `FOI-030`).

## Security and data

- **FOI-060** The debug output of the draft SHALL hold no part of the formula.

The user types and pastes; the host gives stored formulas. *Denial of service:* the text has a limit (`FOI-030`), and
`math-typesetting` limits depth and work. *Information disclosure:* nothing is loaded, stored or logged. No secrets,
authentication or cryptography.
