# diagram-view: overview (feature, v3)

Basis: `rune-kit-extended-architecture@v7`. It builds on `graph-editing@v1`. Roadmap: F-23, F-151.

## Goal

Users look at a Mermaid diagram or a graph of nodes and links that the host supplies, and zoom, pan and fit it
(`RKE-044`). Mermaid text can come from anyone. This version lets the user change a graph in the drawing, where the
application allows it.

## Scope and non-goals

| In scope | Non-goal |
|---|---|
| `DiagramView`: Mermaid text drawn by Rune's renderer | Dragging in Mermaid diagrams: their text says what they show |
| `GraphView`: nodes and links by identity, positions from the host | Automatic layout (F-28), ports and kinds of nodes (`node-editor@v1`) |
| Zoom, pan, fit and 100% by pointer, buttons and keyboard | Fences inside documents (`document-viewer@v3`): Rune draws them down instead of across where they are too wide, and never below 75 percent |

## Success criteria

- Every diagram of the gallery page is drawn, or shown as text with a reason.
- A user finds and follows a link of the graph of the gallery page by keyboard alone (journey J3).
- On a phone the texts of a diagram can be read without a zoom, and its first part shows (journey J5).
- A user moves, links, names, adds and deletes nodes of the graph with a pointer, and all of it with the keyboard too (journey J6).
- No text, whatever it holds, stops the application (tests with hostile texts).

## Assumptions and dependencies

- Rune's Mermaid renderer of the pinned revision draws the diagram; what it cannot draw cannot be drawn here.
- The host gives positions for the nodes of a graph; automatic layout is a later feature (F-28).
- The Cargo feature `diagrams` is on; editing needs `node-editor`.

## Decisions and alternatives

Module `view.graph`, feature `diagrams`. Both views use Rune Kit's zoom and pan state (`ZoomPan`),
with one set of buttons and keys; the graph view shares its pane with the other graph views. Rune's Mermaid renderer parses and lays out; the view bounds the text before that.
`GraphView` is its own view: Rune's node graph is an editor with English texts and ports.

The first four rows are new; the others stand as in version 2:

| Question | Decision |
|---|---|
| The model of `NetworkMapView` for editing? | No: its links have no names and no identity, and both show here |
| Editing with the feature `diagrams` alone? | No: history, texts and buttons belong to `node-editor` |
| Rows and columns that catch a node? | Yes: lines run along the axes, and a node a little beside its row bends each of them |
| A press on the selected node opens it. And while editing? | It does nothing then; Enter opens, a double press gives a name (`GRE-029`) |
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
| After free moves two lines can run along each other (`DGM-020` holds for rows and columns) | low | Rows and columns catch a dragged node (`DGM-031`) |
| A hostile diagram takes much time | low | The length and the layout effort of each line are checked before reading; Rune limits items to 400 and nesting to 8 |

## Open points

None.

## Release and rollback

The interface only grows. Without `on_edit` the graph view works as before. It is taken back by a release without it; no stored data
depend on it.
