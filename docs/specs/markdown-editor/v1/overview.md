# markdown-editor: overview (feature, v1)

Non-normative. Requirements (`MDE-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users can write Markdown beside a live preview (F-32).

## Scope and non-goals

1. **Model** (`model.editor`): each action of an editor as a function from a text and a selection to one change of the
   text. Pure Rust; the block editor and comments use the same changes.
2. **View** (`view.editor`, Cargo feature `editors`): `MarkdownEditor` with toolbar, source, preview and save status.

**Non-goals:** writing in the preview (F-87), comments (F-108), working on one text with several people, a spelling
dictionary of our own, storing drafts, opening files.

## Success criteria

- A user makes a heading, a list with boxes to tick, a link and a table in the gallery without typing a sign.
- The journeys run with the keyboard alone, and at a width of 390 points.
- A key in a document of 1 MB takes less than 100 ms in a release build.

## Assumptions and dependencies

- Rune Kit's code editor holds the source; its undo, selection, clipboard and input methods are used as they are.
- The preview is the document viewer (`document-viewer@v1`) with its rules for links, pictures and limits.

## Decisions and alternatives

- **No second reader of Markdown** (`RKA-042`). The actions know the signs at the start of a line and around a word;
  what the document means is decided by Rune's reader alone, in the preview.
- **Changes instead of new texts.** An action returns the smallest range to replace and the new selection. The undo
  history stays small, and other parts can move their places along with the change.
- **The preview follows the caret**, not the scroll position: the position of a line in the source and of its block in
  the preview are not proportional, while the block of the caret is known.
- **Tab moves on** unless a list is selected, so that nobody is caught in the text.

## Risks

| Risk | Level | Response |
|---|---|---|
| Reading a large document again for each key is slow | medium | Limit of 1 MiB, measured (`a_key_in_a_large_document`); above 100,000 bytes the preview follows line by line |
| An action and Rune's reader disagree about unusual Markdown | low | The preview shows what is meant; every action can be undone |

## Open points

None.

## Release and rollback

Additive. It is taken back by a release without the feature `editors`; no stored data depend on it.
