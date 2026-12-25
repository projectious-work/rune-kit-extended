# diagram-view: overview (feature, v1)

Basis: `rune-kit-extended-architecture@v3`. Roadmap: F-23.

## Purpose

Users look at a Mermaid diagram or a graph of nodes and links that the host supplies, and zoom, pan and fit it
(`RKE-044`). Mermaid text can come from anyone.

## Scope

| In | Out |
|---|---|
| `DiagramView`: Mermaid text drawn by Rune's renderer | Editing diagrams or graphs |
| `GraphView`: nodes and links by identity, positions from the host | Automatic layout (F-28) |
| Zoom, pan, fit and 100% by pointer, buttons and keyboard | Fences inside documents (`document-viewer@v1` is frozen) |

## Approach

Module `view.graph`, feature `diagrams`. Both views use Rune Kit's zoom and pan state and pane (`ZoomPan`, `Canvas`),
with one set of buttons and keys. Rune's Mermaid renderer parses and lays out; the view bounds the text before that.
`GraphView` is its own read-only view: Rune's node graph is an editor with English texts and ports.

## Open questions

| ID | Question | Recommendation |
|---|---|---|
| D1 | Rune Kit's node graph instead of an own `GraphView`? | Own view until Rune's texts can be replaced and links need no ports |
| D2 | Are zoom and pan events? | No; transient view state, like the scroll position of `document-viewer@v1` |
| D3 | `diagram_bytes` for Mermaid fences in `DocumentView`? Rune draws them when `diagrams` is on | Add the check in `document-viewer@v2` |
| D4 | The wheel in the graph view zooms, in the diagram view it pans | Keep, until Rune tells a view about a live pan |
| D5 | Text of skipped Mermaid lines | Not reported: Rune draws the rest and does not say which lines it skipped |
