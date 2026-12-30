# cross-references: overview (feature, v1)

Non-normative. Requirements (`XRF-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Authors name a theorem, formula, figure, table or section once and refer to it by that name. Readers see its word and its number,
which are always right, and reach it with one press (roadmap F-142).

## Scope and non-goals

The counting, the labels and the words of a reference are in `model.references` and use no item of Rune. They work in the document
view, in the block editor and on the pages for print, once the host switches them on.

**Non-goals:** references from one document to another; page numbers in references; lists of figures and theorems, which a host can
make from `References::targets`; numbers for single lines of a formula; citations of literature, which are roadmap F-143; own kinds of
statements that an author defines.

## Success criteria

- A text with ten references needs no change after a theorem was put before the first one.
- A host switches the numbers on with one call for each document.

## Assumptions and dependencies

- `document-viewer@v4` draws the text, its links and, with the feature `math`, its formulas.
- `block-editor@v1` and `print-view@v1` hold their own texts and call the same rules.

## Decisions and alternatives

- **Labels as in Pandoc and Quarto** (`{#thm:a}`, `@thm:a`): the text stays readable Markdown where nothing numbers it. The commands of
  LaTeX (`\cref`, `\ref`, `\eqref`) are read as well, because authors paste them.
- **`[!theorem]` at the start of a quote**, as in the notes of GitHub: other programs show a quote with its text, so nothing is lost.
- **Off until the host asks**: an `@` in a chat or in notes means something else there.
- **A name counts only if it exists**: `@anna` or a mail address never becomes a reference.
- **The source is never changed**: numbers are made while drawing. What an author copies is what they wrote.
- **The word comes from the kind, the language from the host**: the same text reads "Theorem 1" or „Satz 1".

## Risks

| Risk | Level | Response |
|---|---|---|
| A text of a stranger is made to stop the window | medium | Limits for labels, targets and faults; tests with hostile texts |
| Text of someone else that looks like a label is taken for a reference | low | Only labels of the document count (`XRF-022`) |

## Open points

None.

## Release and rollback

The rules are new and off at first. Without them each view draws as before; nothing is stored.
