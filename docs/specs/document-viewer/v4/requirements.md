# document-viewer: requirements (feature, v4)

Refines `RKE-043`, `RKE-052`, `RKE-053`, `RKE-066`, `RKA-042`, `RKA-043` and `RKA-056` to `RKA-060`.

## Terms

**source** the Markdown text, **outline** the headings at the top level of the source in their order, **match** one
place that search finds, **current match** the one that next and previous move, **formula** a part of the source in one of the forms of `formulas`.

## State

- **DOC-001** Setting a source SHALL check `document_bytes` before parsing and `markdown_nesting` before drawing. If
  one is exceeded, then the result SHALL be `limit_exceeded` with the name of the limit and the state SHALL keep its
  old source.
- **DOC-002** The outline SHALL give level, plain text and block key of each heading.
- **DOC-003** Search SHALL find text as it is drawn, as `search` says, and SHALL give the number of matches. An empty
  query SHALL give none.
- **DOC-004** Next and previous SHALL move the current match and wrap at the ends.
- **DOC-005** When the source changes, the matches SHALL be found again; the current match SHALL stay within them.

- **DOC-007** Where the feature `diagrams` is on, setting a source SHALL also check `diagram_bytes` for each Mermaid
  fence, also in lists and quotes, before one is laid out, with the result of `DOC-001`. Where it is off, a Mermaid
  fence SHALL be drawn as code and SHALL NOT be checked.
- **DOC-008** Setting a source SHALL refuse a document with a paragraph, heading, table cell or image description whose layout or
  search for web addresses costs far more than its length, with `limit_exceeded` and the limit name `paragraph_effort`, and keep
  the old document. This limit is fixed. The effort grows with the length of a paragraph and the number of its joined signs, marks
  and styles, and with the length and marks of a line of code; text of 5,000 characters in any script in one paragraph stays below it.
  A string of a data block is refused by the same measure.
- **DOC-009** The limit `paragraph_effort` SHALL also hold for what is laid out or searched together: the texts of `together`, and
  the search for web addresses in all texts of the document. A document above one of the counts of `fixed_counts` SHALL be refused in the same way.
  The summary that a data block shows SHALL end slow texts early with an ellipsis.
- **DOC-006** The source is the only committed state of `DocumentState` (`RKA-065`). Query, current match, marked
  heading and scroll position are transient; no event reports them.

## View

- **DOC-010** The document SHALL be drawn with Rune Kit's Markdown renderer and `DocumentTokens`, its text at most
  `content_width` wide.
- **DOC-011** When the user selects an entry of the outline, the view SHALL scroll to its heading, and the outline SHALL
  mark that entry. After the source changed, the mark SHALL stay with the heading of the same level and text, the
  nearest one, and SHALL go when there is none. An outline of more than 200 headings SHALL build only those in view.
- **DOC-012** Matches SHALL be marked, the current one by more than color, and the view SHALL scroll to it, also when
  its block is far away and not drawn yet. Of more than 500 matches, the 500 around the current one SHALL be marked,
  because the cost of drawing the marks must not grow with the document.
- **DOC-013** The outline and the search SHALL work by keyboard and by pointer, with the roles of `roles`.
- **DOC-014** The user SHALL be able to select and copy text, and to copy the source.
- **DOC-015** Loading, empty and failed documents SHALL show the presets of `navigation-and-states`.

## Links, images and blocks

- **DOC-020** Activating a link SHALL emit one event of the kind in `link_kinds`. The view SHALL open nothing.
- **DOC-021** A target whose scheme is not in the allow list SHALL be drawn as plain text and SHALL emit nothing. The
  comparison SHALL ignore case, and white space, control characters or characters that are drawn without a visible sign in a target
  SHALL make it refused.
- **DOC-022** Without a resolver of the host, each image SHALL be a placeholder with its alternative text, and nothing
  SHALL be requested.
- **DOC-023** An image from the resolver SHALL be drawn only if it is decoded, its width times height is within
  `image_pixels` and the memory that its decoded form holds (`Image::decoded_bytes`: pixels, smaller levels and
  frames) is within `image_bytes`. Otherwise it SHALL be a placeholder; an image that is still decoding has no size yet
  and is one until the view is built again.
- **DOC-024** Raw HTML SHALL be drawn as text.
- **DOC-025** Renderers of fenced blocks SHALL apply to one document only. A block without a renderer SHALL be drawn as
  code.

## Formulas

These requirements hold where the feature `math` is on. Where it is off, the document SHALL be drawn as without them.

- **DOC-030** A formula SHALL be set wherever text stands: in paragraphs, headings, lists, quotes and tables on the line of the text and
  in its size and color, and one of its own centered on a line of its own. It SHALL have its words as a name for assistive technology.
- **DOC-031** What the reader does not take for a formula, and a formula that `view.math` cannot read, SHALL stay as it is written.
  WHEN the host turns formulas off, their source SHALL be drawn.
- **DOC-032** Search SHALL count only what it can mark: the source of a set formula SHALL give no match. The source to copy SHALL hold
  each formula as it is written.
- **DOC-033** A formula in a line that is wider than its column SHALL become smaller down to `smallest`; one that is still wider, and a
  wide one of its own, SHALL scroll within the column.
- **DOC-034** A document above `together` SHALL show all its formulas as source, and SHALL NOT be refused for them.

## Security

**Trust boundary (*STRIDE*):** the source comes from anyone. *Denial of service:* limits before drawing (`DOC-001`,
`DOC-007` to `DOC-009`, `DOC-023`, `DOC-034`). *Information disclosure:* nothing is requested without the host (`DOC-022`). *Spoofing:* links are only
reported, with their real target (`DOC-020`, `DOC-021`). Errors never contain text of the document (`RKA-060`).

## Quality

- **Security (resistance):** a diagram above 262,144 bytes is refused before it is laid out (`DOC-007`), in lists and quotes
  too.
- **Compatibility (co-existence):** 0 tests of version 3 had to change.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the Markdown source may come from anyone. *Tampering* and
*elevation of privilege:* raw HTML is drawn as text (`DOC-024`), and a renderer of blocks serves one document only
(`DOC-025`). *Spoofing:* a link opens nothing by itself, and a target outside the allow list is plain text (`DOC-020`,
`DOC-021`). *Information disclosure:* no image is requested without a resolver of the host (`DOC-022`), so opening a
document tells nobody. *Denial of service:* size, nesting, diagrams and effort are checked before drawing (`DOC-001`, `DOC-007` to `DOC-009`),
images before they are drawn (`DOC-023`). *Repudiation* does not apply.

**Deviations from the architecture (`RKA-056`):** the host decodes images, so the view checks them after decoding and
not from the header, and it sees no encoded bytes. An image over a limit is a placeholder instead of the error
`limit_exceeded`. `image_bytes` counts decoded memory, with a default of 256 MiB instead of 16 MiB, so that an image
of 40 million pixels at 4 bytes with its smaller levels fits. A host that reads images from strangers limits the file
and the header before it decodes.

**Data and class:** the source and the search text, in memory only; class set by the host. Copy puts text on the
clipboard when the user asks for it. **Retention and deletion:** nothing is stored. **Secrets, authentication,
cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
