# comments: overview (feature, v1)

Non-normative. Requirements (`COM-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users can discuss a place in a document or a record (F-108).

## Scope and non-goals

1. **Places** (`model.editor`): words of a document that keep their place while the text changes. Pure Rust.
2. **Marks** (`view.editor`): both editors mark the places, report a wish for a comment and the place that the caret
   reaches, and scroll to a place.
3. **Conversations** (`view.comments`, Cargo feature `editors`): `Comments`, a column with the conversations, and
   `CommentBadge`, the button of a record or field.

**Non-goals:** storing or sending comments, rights beyond "own comment", naming people in a comment, styles in a
comment, notices about new comments, marks in the read-only viewer.

## Success criteria

- A user comments on words, answers, changes, deletes and resolves in the gallery without a pointer.
- A place keeps its words after typing before it, undo, parting a block and opening a text that changed elsewhere.

## Assumptions and dependencies

- The host gives the identities, the names and the times as they shall read; the library has no clock and no people.
- The host stores places beside its comments and gives both when it opens a document.

## Decisions and alternatives

- **The column knows no document.** It shows what a conversation is about as words. So it serves records too, and
  `view.comments` needs no editor.
- **The host does every change.** The column reports a request and waits; it never shows a comment that the host does
  not have. The alternative, to show it at once, would have to take it back after a failure.
- **A place is a range with its words**, not a sign inside the text. The document stays free of comments, and its
  Markdown is the same with and without them.
- **Lost words are said, not guessed.** If the words are gone the conversation stays and says so.

## Risks

| Risk | Level | Response |
|---|---|---|
| The same words stand in the text more than once | medium | The nearest one counts; the block is looked at first |
| A host forgets to remove the mark of a comment that was given up | low | `Discarded` says it; the gallery shows how |

## Open points

None.

## Release and rollback

Additive. It is taken back by a release without `Comments`; documents and stored comments are not affected.
