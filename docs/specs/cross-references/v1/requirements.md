# cross-references: requirements (feature, v1)

Normative, *EARS* style. IDs `XRF-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which prevails for
them. **A statement** is a quote that begins with a sign of `notation.statements`. **A target** is a part of a document with a label.
**The rules** are `ReferenceRules`; without them a view SHALL draw as if this specification did not exist.

## Labels

- **XRF-001** A label SHALL be made of the characters of `labels`. A reference SHALL end where its label ends, so that a full stop or a
  bracket after it is text.
- **XRF-002** Headings, statements and captions SHALL take the label at the end of their first line or text, in the form
  `{#label}`; formulas of their own SHALL take the one of `\label`.
- **XRF-003** A quote that begins with a sign of `notation.statements` SHALL be that statement. What follows the sign on the same line
  SHALL be its title.
- **XRF-004** A paragraph with a label of `notation.captions` SHALL be the caption of that kind. If it holds nothing but the label and
  stands after a picture, the description of the picture SHALL be the caption.

## Numbers

- **XRF-010** Each kind SHALL be counted from 1 in the order of the document, or all statements together where the rules say so.
  A formula SHALL have a number only if it has a label. A proof SHALL have no number.
- **XRF-011** Where the rules number headings, no two headings SHALL have the same number, whatever levels an author leaves out. A single
  highest heading at the start SHALL be the title and have none. Where the rules count by section, the counts SHALL begin again with
  each highest heading and carry its number in front.
- **XRF-012** A formula with `\tag` SHALL have what the author wrote there in place of a number, and SHALL NOT be counted.

## References

- **XRF-020** A reference SHALL read as the word and the number of its target. Several in one reference SHALL be grouped by their kind
  and sorted; three or more numbers in a row SHALL be a range. A section without a number SHALL read as its title.
- **XRF-021** Every word SHALL come from `ReferenceMessages`, in English and German.
- **XRF-022** A reference to a label that no part has SHALL stay as it is written. The host SHALL be able to read it, and each label that
  stands twice, from `References::faults`; a reference to such a label SHALL lead to the first part.
- **XRF-023** A reference in code or in a link, and one with a backslash before its `@`, SHALL stay text. In a formula only `\ref` and
  `\eqref` SHALL be references.

## Display

- **XRF-050** A statement SHALL begin with its word, number and title in strong type, a proof with its words in slanted type; the last
  words of a proof SHALL be followed by a square. A formula SHALL have its number in brackets at the right edge, in the middle of its
  height.
- **XRF-051** In the document view a reference SHALL be a link. WHEN a user presses it, its target SHALL come into view, and the host SHALL
  get the event `Link(Anchor(label))`.
- **XRF-052** `DocumentState::source` SHALL give the text as the author wrote it. Numbers SHALL NOT let a document exceed a limit that its
  source keeps; the source SHALL then be drawn as it is written.
- **XRF-060** On the pages for print, headings, texts, points and formulas SHALL be numbered in their order, with references as words.
- **XRF-070** In the block editor, a block or cell that has the focus SHALL show what the author wrote, and every other the numbers and
  words. This SHALL need the feature `math`.
- **XRF-071** The Markdown of the block editor SHALL hold every label, sign and reference as it was read. Each statement SHALL be a quote of
  its own.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Performance efficiency: time behaviour | eight hostile documents are read in under 30 seconds together, in a build without optimization | `XRF-040` |
| Compatibility: co-existence | 0 tests of the document view had to change | rules off |

## Security and data

- **XRF-040** A label, a list of labels or a `\tag` beyond its limit in `limits` SHALL stay as it is written, and targets after the last one
  allowed SHALL have a number but no references. Counting SHALL take no longer than the measure under "Quality".
- **XRF-041** Faults SHALL hold no text of a document but labels. Errors SHALL hold none at all.

**External surfaces and trust boundaries (*STRIDE*):** the text of a document is untrusted input.

| Threat | Control |
|---|---|
| *Spoofing*: a reference looks like a link to elsewhere | A reference leads only within its document (`XRF-051`) |
| *Tampering*: a label changes how the text around it is read | The characters of a label (`XRF-001`); titles go into the text with their signs escaped |
| *Repudiation* | Not the task of a view |
| *Information disclosure* | `XRF-041`; the library writes no log |
| *Denial of service*: many labels, long lists | `XRF-040` |
| *Elevation of privilege* | Nothing in a text is run or opened |

**Data and class:** documents, in memory only; class set by the host. **Retention and deletion:** with the state of the host.
**Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
