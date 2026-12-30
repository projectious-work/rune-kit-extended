# cross-references: acceptance journeys (feature, v1)

## J1 Read a paper

1. Open a text with a definition, a theorem, its proof, a lemma, a corollary, a table, a figure, two numbered formulas and one with
   `\tag`: each has its word and number (`XRF-002` to `XRF-004`, `XRF-010`, `XRF-012`, `XRF-050`).
2. Read a paragraph that refers to all of them, one by one and together (`XRF-020`). The same signs in code, after a backslash, in a mail
   address and with an unknown name stay text (`XRF-001`, `XRF-022`, `XRF-023`).
3. Press a reference to a theorem that is far below: it comes into view, and the host hears of it (`XRF-051`).
4. Copy the source: it is what the author wrote (`XRF-052`).

## J2 Choose how to count

1. On the page `references` of the gallery, switch on the numbers of sections, the count in each section and one count for all: the
   numbers and every reference change (`XRF-010`, `XRF-011`).
2. Leave out a level of the headings: no number stands twice (`XRF-011`).
3. Take the German words (`XRF-021`).

## J3 Write

1. Write an own text there. Refer to a name that does not exist and use another twice: the page names both (`XRF-022`, `XRF-041`).
2. Open the paper in the block editor: it shows the same numbers. Press a theorem: its signs show (`XRF-070`).
3. Write the document as Markdown and read it again: labels and numbers are the same (`XRF-071`).

## J4 Print

1. Give headings, a theorem, formulas and points to the print view: the page has the numbers and the words (`XRF-060`).

## J5 A document from a stranger

1. Open thousands of theorems that refer to each other, and texts of nothing but beginnings of labels and commands: the window does not
   wait (`XRF-040`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `XRF-001` to `XRF-012`, `XRF-020`, `XRF-022`, `XRF-023` | test | J1 and J2, `src/model/references/tests.rs` and `tests/cross_references.rs` |
| `XRF-021` | test | J2, `src/view/messages/references.rs`, `tests/german_texts.rs` |
| `XRF-040`, `XRF-041` | test | J5 and J3, `src/model/references/tests.rs` and `tests/cross_references.rs` |
| `XRF-050` to `XRF-052`, `XRF-060` | test | J1 and J4, `tests/cross_references.rs` |
| `XRF-070`, `XRF-071` | test | J3, `src/view/editor/blocks/shown.rs` and `tests/cross_references.rs` |
| `XRF-010`, `XRF-022` | test | J2 and J3, `tests/gallery_references.rs` |
| `XRF-050`, `XRF-051` | demonstration | The page `references` of the gallery |
