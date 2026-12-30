# Write documents from blocks

## In short

Users write a document from blocks: headings, lists, tasks, quotes, code, tables and pictures. They see the finished document while they
write. A slash opens a list of all blocks, an at sign finds people or things to name. The application stores the document, which can be
written as Markdown at any time.

## What changes

| Topic | Before | After |
|---|---|---|
| Writing a document | In Markdown, beside a preview | Also in the document itself, without any sign |
| Tables | Written with bars and dashes | Written in their cells; rows and columns come from a menu |
| Formulas | Not possible | Set as in a printed paper; the block in which one writes shows the source |
| Naming someone | Only as plain words | A name from the application, which the document keeps apart from others of the same name |

## What it looks like

![A document of blocks](design/document.png)

![The command menu on a phone](design/phone.png)

![How a name comes into the text](diagrams/names.toml)

## What you decide

| Point | What it means |
|---|---|
| The document can be written as Markdown | It can be read by the viewer and by other programs. What Markdown has and blocks do not have, such as HTML, becomes plain text, and the editor says so. |
| Selection stays within one block | Several blocks cannot be selected at once in this version. |
| Blocks move with keys and a menu | Dragging a block with the pointer is not part of this version. |
| Up to 2,000 blocks and 1 MiB | Larger documents are refused; the application can set other limits. |

## Terms and idea explained

- **Block:** one part of a document that stands for itself, such as a heading, an item of a list or a table.
- **Command menu:** the list that opens behind a slash and makes a block.
- **Markdown:** plain text in which a few signs stand for form, such as `**bold**` or `# Heading`.

Example: Ben plans an open day. He types a slash and "ta", presses Enter, and writes the stations into the table that appears. In the
sentence below he types an at sign and "ad", and picks Ada from the list. Then he saves.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |
| Security test of the release | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Markdown that the editor writes gives the same document when it is read again. | `BLE-003` |
| Every action is one step of undo. | `BLE-017` |
| What the user types while the application saves is never shown as saved. | `BLE-041` |
| A formula is the same one after saving and opening, and an amount in dollars stays an amount. | `BLE-080` |
| A document that would stop the application is refused, and the old one stays. | `BLE-050`, `BLE-051` |
| Everything works with the keyboard. | `BLE-061` |
| The text appears in no error and no debug output. | `BLE-070` |

## The contract in prose

The host owns the document and hands it to the editor, as blocks or as Markdown. Rune's own reader reads the Markdown; the editor adds
only what it needs to write it again. A document that was written and read is the same one, and what blocks cannot say becomes plain text
with a notice for the user.

Each block has its kind, its level and its words. Enter parts a block, Backspace at its start makes it plain text and then joins it with
the one above. Signs at the start of a line and the command menu make other kinds. The arrows go through all blocks, cells and dividers, so
the pointer is never needed. Tab changes the level of an item and walks through the cells of a table; elsewhere it leaves the text.

A name comes from the host: the editor asks with the letters behind the sign, and only the answer to the newest request counts. The
document keeps the identity beside the name. Pictures and saving work with the same kind of requests, and an answer that comes too late
changes nothing. An address of a link is checked by the rule by which the viewer opens links, and pressing one only reports it.

Documents, tables and paragraphs have limits. What would exceed one is taken back, and the editor says so. No part of the text appears in
an error or in debug output.
