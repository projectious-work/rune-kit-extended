# document-viewer: acceptance journeys (feature, v4)

## J1 Read and move

1. Open a document with three levels of headings and one heading inside a quote: the outline lists the three, not the
   quoted one (`DOC-002`). Select the last by keyboard: the view shows it and the outline marks it (`DOC-011`, `DOC-013`).
2. Select text and copy it; copy the source: both arrive (`DOC-014`).

## J2 Search

1. Search *muller* in a text with *Müller* and *MÜLLER*: two matches. Next twice: the first is current again
   (`DOC-003`, `DOC-004`, `DOC-012`). Shorten the source: the current match still exists (`DOC-005`).

## J3 A document from a stranger

1. `https`, relative and `#` targets give one event each of their kind. `javascript:`, `JavaScript:`, `file:` and a
   target with a line break are plain text (`DOC-020`, `DOC-021`).
2. An image shows its alternative text, and the resolver-less view requests nothing. With a resolver, an image above
   a limit of bytes or pixels stays a placeholder (`DOC-022`, `DOC-023`).
3. `<script>` is drawn as text (`DOC-024`). A block with a renderer is drawn by it in this document only (`DOC-025`).
4. A source above each limit gives `limit_exceeded`, and the old document stays (`DOC-001`). With `diagrams`, so does a
   Mermaid fence above `diagram_bytes`, also inside a list or a quote; a longer block of other code is drawn (`DOC-007`).
5. A document with a paragraph above `paragraph_effort` is refused with that name, and the old document stays; a paragraph of
   5,000 characters in any script is drawn (`DOC-008`).
6. A document of many paragraphs that are each below the limit but not together, a list of 60,000 items and a source of 600,000
   lines are refused with that name; a list of 5,000 items is drawn (`DOC-009`).

## J4 States

1. Loading, empty and failed show their presets, in light and dark (`DOC-010`, `DOC-015`).

## J5 Read formulas

1. Open a text with `$a^2$` in a paragraph, a heading, a list, a quote and a table, a formula of its own and a block of `math`:
   all are set, and a screen reader hears their words (`DOC-030`). `$5 to $10`, code and a formula that cannot be read stay as they are written (`DOC-031`).
2. Search a word that stands in a formula and beside it: only the one beside it counts. Turn the formulas off: the source shows, and
   both count (`DOC-032`).
3. In a narrow column a wide formula shrinks or scrolls, and nothing is cut off (`DOC-033`).
4. A document with more formulas than `together` shows their source, and the window does not wait (`DOC-034`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `DOC-001` to `DOC-006` | test | J1 to J3 |
| `DOC-007` | test | J3, step 4, with and without the feature `diagrams` |
| `DOC-008` | test | J3, step 5 |
| `DOC-009` | test | J3, step 6 |
| `DOC-010` to `DOC-015` | test | J1, J2 and J4 |
| `DOC-020` to `DOC-025` | test | J3 |
| `DOC-030` to `DOC-034` | test | J5, `tests/document_formulas.rs` |
| `DOC-030` | demonstration | The page `documents` of the gallery |
