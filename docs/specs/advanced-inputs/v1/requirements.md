# advanced-inputs: requirements (feature, v1)

Normative, *EARS* style. IDs `ADV-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## All five

- **ADV-001** Each input SHALL show its label, marked as required by text when the host says so, its hint and its
  error text, and SHALL be disabled when the host says so or gives no handler.
- **ADV-002** Each completed user action SHALL report one event, typing one for each change of the text; a refused or cancelled gesture that changes nothing
  of the host SHALL report none. The view SHALL NOT change the data of the host.
- **ADV-003** Every action SHALL be possible by keyboard, and every supplied text SHALL come from `Messages`.
- **ADV-004** Work per frame SHALL depend on what is visible, not on the number of items.

## Number

- **ADV-010** Text SHALL be read with the decimal and group separator of `Locale` into an exact decimal. No binary
  floating point SHALL be used, and the typed text SHALL be kept.
- **ADV-011** If text has another character, a second decimal separator, a group separator that does not split the
  whole part into a first group of 1 to 3 digits and further groups of 3, or no digit, then it SHALL be reported as
  `NumberError::Invalid` and SHALL give no value. This is the `invalid_number` of `RKA-082` for a field.
- **ADV-012** A number of more than 28 digits or 10 decimal places, or more places than the host allows, SHALL be
  reported, not rounded.
- **ADV-013** A value below the least or above the greatest SHALL be reported and give no value.
- **ADV-014** Arrow up and down SHALL add and subtract one step, PageUp and PageDown ten, held within the bounds. An
  empty field SHALL take zero held within the bounds. Text that is invalid SHALL NOT be changed by these keys.
- **ADV-015** An error of the text SHALL be shown once the user left the field or pressed Enter. A commit SHALL be
  reported on Enter, and on leaving only if the text changed since the last commit.

## Tags

- **ADV-020** Enter or a comma SHALL add the typed tag; a pasted text with commas, tabs or line breaks SHALL add all
  its parts as one action. Outer spaces SHALL be dropped and empty parts ignored.
- **ADV-021** A part that is a tag already (case ignored), is longer than the limit or exceeds the number of tags
  SHALL NOT be added and SHALL be named with its reason. A text of more than 10 000 characters SHALL be refused.
- **ADV-022** Backspace in the empty field SHALL remove the last tag; each tag SHALL have a button that removes it.
- **ADV-023** Suggestions of the host that are not tags yet SHALL be listed, at most 8; arrows choose one, Enter or a
  press adds it, Escape hides them.

## Transfer list

- **ADV-030** The first list SHALL show the items not chosen, in the host's order; the second the chosen ones, in the
  order in which they were moved; items moved together keep their order.
- **ADV-031** Each list SHALL have a search over the labels, case ignored.
- **ADV-032** "Move" SHALL move the marked items that the search shows, "move all" all items that it shows. Disabled
  items SHALL NOT be marked or moved.
- **ADV-033** In a list, arrows, Home, End, PageUp and PageDown SHALL move the current item, Space SHALL mark it,
  Ctrl or Cmd with A SHALL mark all shown, and Enter SHALL move the marked ones or else the current one.

## Tree

- **ADV-040** The host SHALL give nodes by identity. An identity twice SHALL be refused with
  `duplicate_id`, a parent that is not loaded with `unknown_id`, and both change nothing.
- **ADV-041** When a node with unloaded children is unfolded, the tree SHALL request them once, show that it loads,
  and show a failure with a way to try again. An answer to a request that is not open SHALL change nothing.
- **ADV-042** A search SHALL list the loaded nodes whose label matches, case ignored, each with the path to it.
- **ADV-043** The host SHALL choose between one and several chosen nodes. A node SHALL be chosen by itself, without
  its parents or children. Disabled nodes SHALL NOT be chosen.
- **ADV-044** Arrows up and down, Home, End, PageUp and PageDown SHALL move the current row; Right SHALL unfold or
  go to the first child, Left fold or go to the parent; Space and Enter SHALL choose.
- **ADV-045** With 10 000 nodes only the rows in view SHALL be built.

## File drop

- **ADV-050** Files that Rune reports as dropped SHALL be checked and reported with their handles. The library SHALL
  NOT open or read them.
- **ADV-051** A file with an ending that is not allowed, that is too large, or whose size is unknown while a size
  limit is set, SHALL be refused and named with the reason. If the accepted files and those the host already holds
  are more than the limit, all SHALL be refused.
- **ADV-052** A button SHALL ask the host to open a file dialog; files from the dialog SHALL pass the same rules.
- **ADV-053** While files are dragged over the place, it SHALL say so by edge and text.

## Quality

- **Functional suitability (correctness):** numbers up to 28 digits and 10 decimal places are read exactly, with a
  difference of 0 (`ADV-010`, `ADV-012`).
- **Performance efficiency (resource use):** with 10,000 nodes only the rows in view are built (`ADV-045`).
- **Interaction capability (accessibility):** 100 % of the actions work by keyboard (`ADV-003`).
- **Security (resistance):** a pasted text above 10,000 characters is refused (`ADV-021`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the user types and pastes text and drops files; the host gives
items and nodes. *Denial of service:* pasted text has a limit (`ADV-021`); a number has a limit of digits
(`ADV-012`); rows are built only when visible. *Tampering:* an answer to an old request changes nothing (`ADV-041`);
rules on endings and size help the user and do not protect the host, which checks what it reads. *Information
disclosure:* debug output of the view's states names no typed text and no file name; no path is shown. *Spoofing*,
*repudiation* and *elevation of privilege* do not apply.

**Data and class:** typed text, chosen identities, file names and handles, in memory only, class set by the host.
**Retention and deletion:** nothing is stored; the host drops the states.
**Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
