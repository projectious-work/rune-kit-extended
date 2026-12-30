# document-viewer: overview (feature, v4)

Basis: `rune-kit-extended-architecture@v7`. Roadmap: F-09, F-130.

## Goal

Users read a Markdown document that the host supplies: they move by its outline, search it, copy from it and follow links that
the host allows. The document can come from anyone, so nothing in it may load or open anything by itself. Version 4 adds
formulas: what stands between dollar signs is set as in a printed paper.

## Scope and non-goals

| In scope | Non-goal |
|---|---|
| View, outline, search with next and previous match | Editing (F-32, `RKE-065`) |
| Links as events; images through a resolver of the host | Loading files or addresses |
| Formulas in the notation of TeX, with the feature `math` | Own macros; numbers and references, which are in `cross-references@v1` |
| Registration of block renderers for one document | Charts and plans in documents; zoom and pan of diagrams (`diagram-view`) |

**Deviations from the architecture:** the shared `Limits` is built here as `DocumentLimits`, and `ResourceResolver` as the closure of
`DocumentView::images`.

## Success criteria

- A reader sees every formula of a paper as it is printed, in light and dark and on a phone (journey J5).
- Documents without formulas behave exactly as with version 3: the tests of version 3 pass unchanged.

## Assumptions and dependencies

- `diagram-view@v1` uses the same limit for diagrams of its own.
- Rune draws the diagrams and reads them for its search as well.
- `view.math` reads and sets one formula, with limits of its own.
- Hosts that need larger diagrams raise the limit themselves.

## Decisions and alternatives

Rune Kit's Markdown renderer draws, parses and searches (`RKA-042`). This feature adds what a viewer needs around it:
limits before parsing, the outline, the current match, the policy for links and the placeholder for images. The outline
uses the keys that Rune gives the top-level blocks, so no second parser finds headings.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Headings inside quotes and lists: in the outline? | No; only headings at the top level structure a document |
| Is raw HTML drawn? | As text, so that a reader sees what the document contains |
| Refuse the document for one diagram above its limit, or draw that diagram as code? | Refuse, as for the other limits: Rune's search also reads each diagram, so a renderer of the view alone would not keep the cost away |
| Can the host change the new counts? | No, like the limit for paragraphs. They stand far above everyday documents |
| Which dollar signs open a formula? | Those that Rune's reader takes for one. A second rule here would disagree with it in rare texts |
| Is the source of a formula found by the search? | No; a match must be visible, and nobody sees the source |
| Refuse a document with too many formulas? | No; its source can still be read |
| Search without accents (*Muller* finds *Müller*)? | Yes, with Rune's folded search |

## Risks

| Risk | Level | Response |
|---|---|---|
| A document with one large diagram is not shown at all | low | The host gets the error with the name of the limit and can raise it |
| A very long list from a machine, such as a log, is not shown | low | The host gets the error and can split the source; as a code block it has no such limit |
| A text with two amounts, such as `$a$`, is taken for a formula | low | `\$` is always a dollar sign, and the host can turn formulas off |

## Open points

None. The questions of the draft are settled above.

## Release and rollback

Hosts turn on the feature `math`; without it nothing changes. The change is taken back by a release with version 3; no stored data depend on it.
