# markdown-editor: requirements (feature, v1)

Normative, *EARS* style. IDs `MDE-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Text and state

- **MDE-001** The host SHALL own the state and store the text. The library SHALL store nothing.
- **MDE-002** WHEN the user changes the text, the editor SHALL report `Changed` and the preview SHALL show the new text
  in the next frame. In a text above 100,000 bytes the preview SHALL follow at the latest when the caret leaves the line.
- **MDE-003** WHEN the host opens a text, the steps of undo and the open requests SHALL go. Every kind of line break
  SHALL become a line feed.

## Actions

- **MDE-010** Bold, italic, strikethrough and code SHALL apply to the selected words, in each selected line for itself,
  or to the word at the caret. Where all of them have the format, also as a part of more words, the action SHALL take it
  away from them and leave it to the others. Between words the signs SHALL be written with the caret between them. Where
  a sign would be read as a letter, or as the end of another format, the text SHALL stay as it is. The signs SHALL go
  around a link that the selection cuts, and SHALL NOT change an address, a picture or where a link leads.
- **MDE-011** Heading, bulleted, numbered and task list, quote and code block SHALL apply to the selected lines and
  replace the sign that a line has. Within a code block no other format SHALL change the text.
- **MDE-012** Each action SHALL be one step of undo and SHALL keep the words of the selection selected.
- **MDE-013** Enter within a list, task or quote SHALL begin the next item with its number or an empty box; in an item
  without words it SHALL end the list.
- **MDE-014** Tab and Shift+Tab SHALL indent the items of a list in the selection. In other text they SHALL move the
  focus.
- **MDE-015** The buttons for link, picture, table and dividing line SHALL insert them so that Rune's reader reads them
  as such, also beside other text, and with the address that the user gave. Words of several paragraphs or list items
  SHALL NOT become a link.
- **MDE-016** The buttons and the menu of headings SHALL show the formats at the caret.
- **MDE-017** Primary modifier with B, I, E, K, S and with Shift+X SHALL do the same as the buttons for bold, italic,
  code, link, save and strikethrough.

## Links and pictures

- **MDE-020** WHEN the user wants a link, the editor SHALL ask for the address. An address that `document-viewer` would
  not open SHALL be refused with words, and the text SHALL stay as it is.
- **MDE-021** WHEN the user wants a picture, the editor SHALL report it with a new `RequestId`. The answer SHALL count
  once and only for the open request; any other SHALL give `Stale`.
- **MDE-022** WHEN the user presses a link of the preview, the editor SHALL only report it.

## Layout

- **MDE-030** The user SHALL choose between the source, both and the preview. Where the host asks for the narrow form,
  source and preview SHALL take turns and the toolbar SHALL be one line that scrolls.
- **MDE-031** WHEN the caret comes to another line while both show, the preview SHALL scroll to the block of that line.
- **MDE-032** IF the preview refuses the text, THEN the editor SHALL say so in its place, and the text SHALL stay
  editable.
- **MDE-033** Without a handler the editor SHALL show the text without tools and change nothing.

## Saving

- **MDE-040** WHEN the user saves, the editor SHALL report the text with a new `RequestId`. While the host has the same
  text already, saving SHALL do nothing; a newer text SHALL first cancel the open request.
- **MDE-041** WHEN the host answers that a text is saved, the editor SHALL compare the present text with that one and
  say `Saved` only if they are the same.
- **MDE-042** IF the host could not save, THEN the editor SHALL show its reason, and saving SHALL stay possible.
- **MDE-043** An answer to any other request SHALL change nothing and give `Stale`.

## Limits

- **MDE-050** IF a text is larger than `document_bytes`, or a line of it would take the layout too much work, THEN
  opening it SHALL give `limit_exceeded` and change nothing.
- **MDE-051** IF a paste, a drop, undo, redo or an action would exceed a limit, THEN the text SHALL stay as it was, and
  the editor SHALL say so. Single letters above `document_bytes` SHALL be allowed.

## Look and use

- **MDE-060** Distances, type and colors SHALL come from the design layer and `EditorTokens`.
- **MDE-061** The toolbar SHALL be one stop of the Tab key with arrows between its buttons. Each action SHALL work with
  the keyboard alone, and each control SHALL have a name for assistive technology.
- **MDE-062** After a button was pressed with a pointer, the focus SHALL be in the source again.
- **MDE-063** The editor SHALL show the number of words and characters.

## Quality

- **Performance efficiency (time behavior):** a key in a document of 1 MB takes less than 100 ms in a release build.
- **Interaction capability (accessibility):** 0 actions need a pointer (`MDE-061`).
- **Reliability (fault tolerance):** 0 texts stop the application (`MDE-050`, `MDE-051`).

## Security and data

- **MDE-070** The debug output of the state, of a change and of an event SHALL hold no part of the text and no address.

The text is data of the host, possibly confidential; it is held in memory only and is not stored, sent or logged. *Denial
of service:* texts have limits (`MDE-050`, `MDE-051`). *Tampering:* links are checked (`MDE-020`) and only reported
(`MDE-022`); raw HTML is text in the preview. *Information disclosure:* nothing is loaded; the host gives the pictures.
No secrets, authentication or cryptography.
