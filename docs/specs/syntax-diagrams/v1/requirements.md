# syntax-diagrams: requirements (feature, v1)

Normative, *EARS* style. IDs `SYD-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Rules and their text

- **SYD-010** The reader SHALL read rules in the forms of ISO 14977, of the W3C and of Wirth, and in BNF: the signs
  `=`, `::=`, `:=` and `:` after a name, bars, commas or spaces, brackets of three kinds, `*`, `+` and `?` after a
  part, counts, exceptions, ranges of letters, letters described in words, and comments.
- **SYD-011** WHERE commas stand between parts, a name MAY have several words. A rule without a sign at its end SHALL
  end where the next one begins.
- **SYD-012** If a text cannot be read, then the reader SHALL refuse it with the line and column of the cause, and SHALL
  NOT put the text into the error.
- **SYD-013** If there are more rules, parts, levels, letters or bytes than the limits, then the model SHALL refuse them.
- **SYD-014** Rules SHALL be written as EBNF that reads as the same rules again. Repetitions of repetitions MAY
  become simpler.
- **SYD-015** A part that is followed by any number of itself, with or without something between, SHALL become one
  repetition.
- **SYD-016** The grammar SHALL tell which names are used and have no rule. Such a name SHALL still be drawn.

## Drawing

- **SYD-020** Letters, other rules and letters described in words SHALL have boxes of three different forms, so that
  color is not needed to tell them apart.
- **SYD-021** The main track SHALL run to the right. A track around what can be left out SHALL lie above it, a track
  back to what is repeated below it. Of several ways the middle one SHALL stay on the main track; where they can be
  left out, that is the way without a box.
- **SYD-022** Boxes SHALL stand at least 12 points apart, no track SHALL go through a box, and all corners SHALL have the same
  radius.
- **SYD-023** WHERE the application gives a width, a rule that is longer SHALL continue in further rows, and the
  drawing SHALL fit into that width if its boxes and the tracks around them do.
- **SYD-024** What is repeated a fixed number of times SHALL show that number at the track back.
- **SYD-025** Each track into a box, around a part or back SHALL end in an arrow.

## Selecting and reading aloud

- **SYD-030** The name of each rule and each box SHALL be a part that the user can select, in the direction of reading.
  Letters SHALL be named in quotes. A name of a rule SHALL come with the text of that rule.
- **SYD-031** The diagram SHALL tell the application which rule a selected part names, and which part is the name over the
  diagram of a rule, so that a press on a box can lead to its rule.

## Quality

- **Reliability (robustness):** any text is read or refused within the limits; nothing stops the application
  (`SYD-013`).
- **Interaction capability (accessibility):** each part has a name in words, and form carries the meaning (`SYD-020`,
  `SYD-030`).
- Zoom, keys, the list for assistive technology and the export are those that all drawings share.

## Security and data

Texts of rules may come from others. They are held in memory only and drawn as plain text. *Denial of service:* size and
depth have limits (`SYD-013`), and an error does not repeat the text (`SYD-012`). No secrets, authentication or
cryptography.
