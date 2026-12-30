# diagram-view: overview (feature, v2)

Basis: `rune-kit-extended-architecture@v7`. Roadmap: F-23.

## Goal

Users look at a Mermaid diagram or a graph of nodes and links that the host supplies, and zoom, pan and fit it
(`RKE-044`). Mermaid text can come from anyone. This version makes the first look at a diagram readable: on a phone
a flowchart opened at 29 percent, too small for any text.

## Scope and non-goals

| In scope | Non-goal |
|---|---|
| `DiagramView`: Mermaid text drawn by Rune's renderer | Editing diagrams or graphs |
| `GraphView`: nodes and links by identity, positions from the host | Automatic layout (F-28) |
| Zoom, pan, fit and 100% by pointer, buttons and keyboard | Fences inside documents (`document-viewer@v3`): Rune draws them down instead of across where they are too wide, and never below 75 percent |

## Success criteria

- Every diagram of the gallery page is drawn, or shown as text with a reason.
- A user finds and follows a link of the graph of the gallery page by keyboard alone (journey J3).
- On a phone the texts of a diagram can be read without a zoom, and its first part shows (journey J5).
- No text, whatever it holds, stops the application (tests with hostile texts).

## Assumptions and dependencies

- Rune's Mermaid renderer of the pinned revision draws the diagram; what it cannot draw cannot be drawn here.
- The host gives positions for the nodes of a graph; automatic layout is a later feature (F-28).
- The Cargo feature `diagrams` is on.

## Decisions and alternatives

Module `view.graph`, feature `diagrams`. Both views use Rune Kit's zoom and pan state and pane (`ZoomPan`, `Canvas`),
with one set of buttons and keys. Rune's Mermaid renderer parses and lays out; the view bounds the text before that.
`GraphView` is its own read-only view: Rune's node graph is an editor with English texts and ports.

The first four rows are new or changed; the others stand as in version 1:

| Question | Decision |
|---|---|
| Rune Kit's node graph instead of an own `GraphView`? | Own view until Rune's texts can be replaced and links need no ports |
| Are zoom and pan events? (deviates from `RKA-065`) | No; transient view state, like the scroll position of `document-viewer@v1` |
| `diagram_bytes` for Mermaid fences in `DocumentView`? | Settled in `document-viewer@v3` (`DOC-007`) |
| Where does a drawing begin? Rune does not tell the place of a node | Take the direction from the text; where Rune turned the drawing, take the turned one |
| Draw a wide flowchart down instead of across on a phone, as in documents? | No: the author chose the direction, and the pane pans |
| The same first look for `GraphView`? | Not yet: its host gives the positions, and `NetworkMapView` and `TopologyView` serve large ones |
| The wheel in the graph view zooms, in the diagram view it pans | Keep, until Rune tells a view about a live pan |
| Text of skipped Mermaid lines | Not reported: Rune draws the rest and does not say which lines it skipped |

## Risks

| Risk | Level | Response |
|---|---|---|
| Rune draws only some kinds of Mermaid diagrams | medium | Other kinds are shown as text with a message, and nothing is lost |
| Rune skips lines it does not understand without saying so | medium | Stated in the summary; the text of the diagram is part of its description |
| The first part does not stand in the middle across, so that a wide drawing opens on its second row | low | The user pans or fits; the scale stays readable |
| A hostile diagram takes much time | low | The length and the layout effort of each line are checked before reading; Rune limits items to 400 and nesting to 8 |

## Open points

None.

## Release and rollback

Nothing changes in the interface. An application that shows a large diagram sees its beginning instead of all of it, until the user
fits. It is taken back by a release without it; no stored data depend on it.
