# block-editor: requirements (feature, v1)

Normative, *EARS* style. IDs `BLE-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Document

- **BLE-001** The host SHALL own the state and store the document. The library SHALL store nothing.
- **BLE-002** A document SHALL be a row of blocks, each with an identity, a kind, a level and words with styles. Only
  items of lists SHALL have a level, at most one below the item above and at most `DEEPEST`.
- **BLE-003** Markdown that a document gives SHALL make an equal document when it is read, except for spaces at the
  edges of words, line breaks at the edges of a block and empty paragraphs.
- **BLE-004** IF Markdown holds something that blocks cannot say, THEN its words SHALL stay as plain text and the editor
  SHALL say so. The same holds for a definition of an address that no link uses. Titles of links and the first number of
  a list SHALL go, and the editor SHALL say so.
- **BLE-005** WHEN the host opens a document, the steps of undo and the open requests SHALL go.

## Writing

- **BLE-010** Enter SHALL part a block at the caret; in an item without words it SHALL lower the level or end the list.
  Backspace at the start of a block SHALL make it a paragraph, and in a paragraph join it with the block above. Shift and
  Enter SHALL begin a new line in the block.
- **BLE-011** The signs `#` to `######`, `-`, `*`, `+`, `1.`, `[]`, `[x]` and `>` with a space at the start of a paragraph
  SHALL make the block that they stand for. Three dashes, or three backticks with a language, and Enter SHALL make a
  divider or code. One step of undo SHALL give the signs back.
- **BLE-012** WHEN the user types `/` at the start of a word, the editor SHALL show the blocks whose names hold the
  letters behind it. Enter or a press SHALL make the block in place of the letters; Escape SHALL leave them.
- **BLE-014** Tab and Shift+Tab SHALL change the level of an item. In a table they SHALL go to the next and the last cell.
  Where they can do neither they SHALL move the focus.
- **BLE-015** Bold, italic, strikethrough, code and links SHALL apply to the selected words, by button and by the keys of
  `markdown-editor`. Code blocks SHALL hold no styles.
- **BLE-016** The user SHALL move a block up and down with what belongs to it, duplicate and delete it, by menu; moving
  also with Alt, Shift and the arrows.
- **BLE-017** Each action SHALL be one step of undo; letters typed one after the other SHALL be one step for each word.

## Links, pictures, names and tables

- **BLE-020** An address of a link that `document-viewer` would not open SHALL be refused with words. WHEN the user opens
  a link, the editor SHALL only report it.
- **BLE-021** WHEN the user wants a picture, the editor SHALL report it with a new `RequestId`. The answer SHALL count
  once and only for the open request; any other SHALL give `Stale`. Words that the user typed in the meantime SHALL stay
  as the description. A picture with an address SHALL never be replaced by another block.
- **BLE-022** WHEN the user types `@` at the start of a word, the editor SHALL report the letters behind it with a new
  `RequestId` and cancel the older one. It SHALL show at most 50 names of the answer, or that there are none. A chosen
  name SHALL stand in the text with its identity.
- **BLE-023** The user SHALL write in the cells of a table, and insert and delete rows and columns and align a column. The
  first row SHALL be the head; the last row and column SHALL stay.

## Moving and reading

- **BLE-030** The arrows SHALL go from each block to the next and the last one, through cells and dividers; Up and Down
  SHALL keep the distance from the side.
- **BLE-031** Only the blocks near the view SHALL be drawn.
- **BLE-032** WHEN the user pastes several lines, they SHALL become blocks as Markdown; in code they SHALL stay lines, and
  a cell SHALL take one line.

## Saving

- **BLE-040** WHEN the user saves, the editor SHALL report the document with a new `RequestId`, and cancel an open one.
- **BLE-041** WHEN the host answers that a document is saved, the editor SHALL say `Saved` only if the present one is
  equal to it. IF saving failed, THEN it SHALL show the reason of the host, and saving SHALL stay possible.

## Limits

- **BLE-050** IF a document exceeds `BlockLimits`, or a text of it would take the layout too much work, THEN opening it
  SHALL give `limit_exceeded` and change nothing. Addresses, identities and names of languages count as text.
- **BLE-051** IF an action, a paste or a letter would exceed a limit, THEN the document SHALL stay as it was, the caret
  SHALL stay in its text, and the editor SHALL say so.

## Formulas

These requirements hold where the feature `math` is on.

- **BLE-080** A formula in a line SHALL stand in the words as it is written, with its dollar signs, and SHALL be written to Markdown so
  that it is read again as the same one. What `document-viewer` does not take for a formula SHALL stay words, also when it is written.
- **BLE-081** A formula of its own SHALL be a block that holds only its TeX. It SHALL hold no styles, and `$$` or a block of `math` in
  Markdown SHALL make it.
- **BLE-082** Formulas SHALL be set in every block and cell that does not have the focus. The block or cell that has it SHALL show the
  source, a formula of its own with the set formula below. A formula that cannot be read SHALL stay as it is written, and a formula of
  its own SHALL say what is wrong.
- **BLE-083** `$$` and Enter in a paragraph, and an entry of the command menu, SHALL make a formula of its own.

## Look and use

- **BLE-060** Distances, type and colors SHALL come from the design layer, `DocumentTokens` and `EditorTokens`. Each
  control SHALL be at least 44 points high where the kit asks for touch.
- **BLE-061** Each action SHALL work with the keyboard alone, and each block, cell and control SHALL have a name for
  assistive technology.
- **BLE-062** Where the host asks for the narrow form, the toolbar SHALL be one line that scrolls.
- **BLE-063** Without a handler the editor SHALL show the document without tools and change nothing.

## Quality

- **Performance efficiency (time behavior):** a key in a document of 1 MB takes less than 100 ms in a release build.
- **Interaction capability (accessibility):** 0 actions need a pointer (`BLE-061`).
- **Reliability (fault tolerance):** 0 documents stop the application (`BLE-050`, `BLE-051`).

## Security and data

- **BLE-070** The debug output of the state, of the document and of an event SHALL hold no part of the text, no address
  and no letters of a search.

The document is data of the host, possibly confidential; it is held in memory only and is not stored, sent or logged.
*Denial of service:* documents have limits (`BLE-050`, `BLE-051`). *Tampering:* links are checked and only reported
(`BLE-020`); raw HTML becomes text (`BLE-004`). *Information disclosure:* nothing is loaded; the host gives pictures and
names. No secrets, authentication or cryptography.
