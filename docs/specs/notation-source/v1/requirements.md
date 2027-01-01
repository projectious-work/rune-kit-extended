# notation-source: requirements (feature, v1)

Normative, *EARS* style. IDs `NTS-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Aid for a notation

- **NTS-001** For each notation in `interfaces.toml` the library SHALL give the options for a text and a caret. Each option SHALL
  replace a range that holds the caret or ends there, on whole characters, also where the text has mistakes elsewhere.
- **NTS-002** For each notation the library SHALL give a help with at least three examples, and for each error of its reader a
  mistake with its place, as far as the reader knows the place, and its cause in words.
- **NTS-003** Each of these texts SHALL have a German one in `NotationMessages`. An application SHALL be able to change each text. IF
  there is no other text, THEN the English one SHALL be used.
- **NTS-004** Above `aided_text` there SHALL be no options. No text, however deep or broken, SHALL stop the program.
- **NTS-005** WHERE a mistake does not keep the text from being drawn, it SHALL say so, and the editor SHALL NOT claim that the
  drawing shows an older text.
- **NTS-006** In PGN the options SHALL be the moves that the rules of chess allow at the caret. WHEN a game is changed, an application
  SHALL be able to show the move at the caret.
- **NTS-007** Where a text gives names, such as persons, signals, works or labels, the options SHALL offer these names.

## Texts for what had none

- **NTS-020** A family SHALL be read from lines with persons, couples and twins. What `write` gives SHALL be read as the same family
  again, for every name.
- **NTS-021** WaveJSON and the text of bit fields SHALL also take what the library draws and WaveDrom does not know, as listed
  in `interfaces.toml`. A scheme, a protein and a chess position with marks SHALL be read from one text each. Texts above the limits
  of their notation SHALL be refused with the cause.
- **NTS-022** WHEN a value of a bit field is changed, only the signs of that value SHALL change in the text, in the same number system.

## The gallery

- **NTS-010** Each example of the 15 pages SHALL follow its text with each change. A button SHALL bring back the first text.
- **NTS-011** IF a text has a mistake, THEN the page SHALL say the mistake and keep the last drawing.
- **NTS-012** WHEN the user changes the drawing itself, such as by a move on the chess board or a bit in a register, the text SHALL
  follow as one step of undo. Further games of the text SHALL stay. WHILE the text has a mistake, a move SHALL be taken back, the
  text SHALL stay as it is, and the page SHALL say so.
- **NTS-013** One example of each page SHALL begin with its help open. Where a page lists many small examples, a button SHALL open the
  text of one.
- **NTS-014** At a width of 360 points the text SHALL stand below the drawing, or a button SHALL switch between both.

## Quality

- **Interaction capability (learnability):** 0 notations without options, help and mistakes in words (`NTS-001`, `NTS-002`).
- **Reliability (fault tolerance):** 0 texts stop the application (`NTS-004`).

## Security and data

- **NTS-030** The words of a mistake SHALL NOT hold a part of the text, except names that the user wrote.

Texts may come from others. They are held in memory only and shown as plain text. *Denial of service:* the limits of each reader and
`NTS-004`. No secrets, authentication or cryptography.
