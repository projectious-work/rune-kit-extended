# document-viewer: overview (feature, v2)

Basis: `rune-kit-extended-architecture@v3`. Roadmap: F-09.

## Purpose

Users read a Markdown document that the host supplies: they move by its outline, search it, copy from it and follow
links that the host allows. The document can come from anyone, so nothing in it may load or open anything by itself.

## Scope

| In | Out |
|---|---|
| View, outline, search with next and previous match | Editing (F-32, `RKE-065`) |
| Links as events; images through a resolver of the host | Loading files or addresses |
| Registration of block renderers for one document | Charts and plans in documents; zoom and pan of diagrams (`diagram-view`) |

## Approach

Rune Kit's Markdown renderer draws, parses and searches (`RKA-042`). This feature adds what a viewer needs around it:
limits before parsing, the outline, the current match, the policy for links and the placeholder for images. The outline
uses the keys that Rune gives the top-level blocks, so no second parser finds headings.

## Open questions

| ID | Question | Recommendation |
|---|---|---|
| V1 | Headings inside quotes and lists: in the outline? | No; only headings at the top level structure a document |
| V2 | Is raw HTML drawn? | As text, so that a reader sees what the document contains |
| V4 | Refuse the document for one diagram above its limit, or draw that diagram as code? | Refuse, as for the other limits: Rune's search also reads each diagram, so a renderer of the view alone would not keep the cost away |
| V3 | Search without accents (*Muller* finds *Müller*)? | Yes, with Rune's folded search |

## Deviations from the architecture

The shared `Limits` is built here as `DocumentLimits`, and `ResourceResolver` as the closure of
`DocumentView::images`.
