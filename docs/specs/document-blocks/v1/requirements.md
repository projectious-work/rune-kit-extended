# document-blocks: requirements (feature, v1)

Refines `RKE-045`, `RKE-066`, `RKA-043`, `RKA-044`, `RKA-056` and `RKA-060`.

## Terms

**block** a fenced code block whose language is a registered kind, **kind** a language with a reader and a drawing.

## Reading

- **DBL-001** A block SHALL be read completely when the source or the kinds are set, never while drawing. A change of
  the source SHALL keep the state of each block whose kind and text are unchanged.
- **DBL-002** `rune-chart` and `rune-plan` SHALL be JSON objects with `schema` and `version` as `schemas` says.
  Unknown or repeated fields, another schema or another version SHALL be refused. Where an object has an unknown field,
  that SHALL be the reason rather than a field that is missing from it.
- **DBL-003** Before reading a block `embed_bytes` SHALL be checked, while reading it `embed_depth` and `embed_items`.
  Of more than `embeds_per_document` blocks, as many again SHALL be refused with that reason and any further one
  SHALL stay code.
- **DBL-004** A refusal SHALL name the reason, the path of schema fields and the byte offset, and SHALL NOT contain
  text of the block.
- **DBL-005** An application SHALL be able to register its own kinds. Without registered kinds every block is code.

## View

- **DBL-010** A drawn block SHALL have a caption, a text summary and the access to its values that its component
  offers: keyboard and table for a chart, a tree grid for a plan.
- **DBL-011** A refused block SHALL show the reason in plain words and its source text as selectable text.
- **DBL-012** A block farther than one block height from the view SHALL build only its caption and summary. It SHALL
  stay reachable by keyboard.
- **DBL-013** The state of a block, such as the viewport of a chart, SHALL belong to `DocumentState`.
- **DBL-014** Each completed action on a block that changes its committed state SHALL emit one
  `DocumentEvent::Block` with the number of the block.
- **DBL-015** The search SHALL leave out blocks: their source, because it could not mark it, and as a limit of this
  version also their captions, summaries and drawn content, which are not part of the Markdown that it searches.
- **DBL-016** An input for a block that is no longer in the source SHALL change nothing that is shown, and the states
  kept for such inputs SHALL number at most one of each type, however many inputs come.
- **DBL-017** The frame of a block SHALL be as high as its content. A chart and the rows of a plan SHALL take at most
  `embed_height`; a plan with fewer rows takes less.
- **DBL-018** Over a block without the focus and without a modifier key the wheel SHALL scroll the document. A drag in
  a chart SHALL NOT select text of the document.

## Security and data

**Trust boundary (*STRIDE*):** block text comes from anyone. *Denial of service:* limits before and while reading
(`DBL-003`), reading once (`DBL-001`), no recursion beyond `embed_depth`. *Tampering:* strict schema (`DBL-002`).
*Information disclosure:* a block names no file or address, and nothing is requested; errors hold no content
(`DBL-004`). *Elevation of privilege:* a block is data only; no code is run. *Spoofing:* titles are drawn as plain
text. A plan spanning more than `plan_days` days SHALL be refused, so that no date range expands without bound.

**Data and class:** block data, in memory only; class set by the host. **Retention:** nothing is stored.
**Secrets, authentication, cryptography:** none.
