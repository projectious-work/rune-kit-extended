# block-editor: overview (feature, v1)

Non-normative. Requirements (`BLE-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users can write documents from blocks with tables, images, mentions a command menu (F-87) and formulas (F-130).

## Scope and non-goals

1. **Model** (`model.editor`): the document of blocks, its changes, its undo and how it is written as Markdown. Pure
   Rust.
2. **View** (`view.editor`, Cargo feature `editors`): `BlockEditor` with toolbar, blocks, menus and save status, and
   `read_blocks`, which makes blocks of Markdown.

**Non-goals:** a selection over several blocks, dragging blocks, colors of code, comments (F-108), working on one
document with several people, storing documents, a format of files of our own.

## Success criteria

- A user makes every kind of block in the gallery without a pointer and without knowing Markdown.
- 20,000 random documents are the same after they were written and read again.
- A key in a document of 1 MB takes less than 100 ms in a release build.

## Assumptions and dependencies

- Rune's text fields hold the words of each block; their selection, clipboard and input methods are used as they are.
- `rune-markdown`, the reader inside Rune, becomes a direct optional dependency at the same revision, with the same
  license. It gives the places in the source that `rune-kit` does not pass on.

## Decisions and alternatives

- **One field for each block** instead of one large field. Rune's rich text has no tables, pictures or tasks, and only
  the blocks in view have to be drawn. The price is that a selection ends at the edge of a block.
- **Blocks are shared.** A step of undo keeps only the blocks that changed, so large documents stay cheap.
- **Markdown is the way out and in**, not a format of our own: other programs read it. A mention is a link with the
  scheme `mention:`; its label is the name.
- **The model does not read Markdown** (`RKA-042`); it only writes it, and signs that would be read as form are escaped.

- **A formula in a line is words with dollar signs**, not a style of its own: every key, the undo and copying work as in other
  words, and a document from a host without the feature `math` is the same one.

## Risks

| Risk | Level | Response |
|---|---|---|
| The writer and Rune's reader disagree | medium | Test with random documents of signs that matter; the writer escapes more than it must |
| A new version of Rune reads differently | low | The test runs with each update |

## Open points

None.

## Release and rollback

Additive. It is taken back by a release without `BlockEditor`; documents remain readable as Markdown.
