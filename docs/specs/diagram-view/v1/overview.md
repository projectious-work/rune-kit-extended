# diagram-view: overview (feature, v1)

Basis: `rune-kit-extended-architecture@v5`. Roadmap: F-23.

## Goal

Users look at a Mermaid diagram or a graph of nodes and links that the host supplies, and zoom, pan and fit it
(`RKE-044`). Mermaid text can come from anyone.

## Scope and non-goals

| In scope | Non-goal |
|---|---|
| `DiagramView`: Mermaid text drawn by Rune's renderer | Editing diagrams or graphs |
| `GraphView`: nodes and links by identity, positions from the host | Automatic layout (F-28) |
| Zoom, pan, fit and 100% by pointer, buttons and keyboard | Fences inside documents (`document-viewer@v1` is frozen) |

## Success criteria

- Every diagram of the gallery page is drawn, or shown as text with a reason.
- A user finds and follows a link of the graph of the gallery page by keyboard alone (journey J3).
- No text, whatever it holds, stops the application (tests with hostile texts).

## Assumptions and dependencies

- Rune's Mermaid renderer of the pinned revision draws the diagram; what it cannot draw cannot be drawn here.
- The host gives positions for the nodes of a graph; automatic layout is a later feature (F-28).
- The Cargo feature `diagrams` is on.

## Decisions and alternatives

Module `view.graph`, feature `diagrams`. Both views use Rune Kit's zoom and pan state and pane (`ZoomPan`, `Canvas`),
with one set of buttons and keys. Rune's Mermaid renderer parses and lays out; the view bounds the text before that.
`GraphView` is its own read-only view: Rune's node graph is an editor with English texts and ports.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Rune Kit's node graph instead of an own `GraphView`? | Own view until Rune's texts can be replaced and links need no ports |
| Are zoom and pan events? (deviates from `RKA-065`) | No; transient view state, like the scroll position of `document-viewer@v1` |
| `diagram_bytes` for Mermaid fences in `DocumentView`? Rune draws them when `diagrams` is on | Add the check in `document-viewer@v2` |
| The wheel in the graph view zooms, in the diagram view it pans | Keep, until Rune tells a view about a live pan |
| Text of skipped Mermaid lines | Not reported: Rune draws the rest and does not say which lines it skipped |

## Risks

| Risk | Level | Response |
|---|---|---|
| Rune draws only some kinds of Mermaid diagrams | medium | Other kinds are shown as text with a message, and nothing is lost |
| Rune skips lines it does not understand without saying so | medium | Stated in the summary; the text of the diagram is part of its description |
| A hostile diagram takes much time | low | The length and the layout effort of each line are checked before reading; Rune limits items to 400 and nesting to 8 |

## Open points

None. The questions of the draft are settled above.

## Release and rollback

A host in the browser offers the file of Rune's Mermaid renderer at an address and sets it, as for diagrams in documents.
`Messages` gets more fields. A host that writes out all of them ends the list with `..Messages::default()`; other hosts
have to do nothing, because the component is used only where a host asks for it. It is taken back by a release without it; no stored data depend on it.
