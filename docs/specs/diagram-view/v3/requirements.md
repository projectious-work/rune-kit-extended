# diagram-view: requirements (feature, v3)

Normative, *EARS* style. IDs `DGM-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them. Refines `RKE-044`, `RKA-056` and `RKA-060`.

## Zoom and pan, both views

- **DGM-001** A view SHALL offer buttons to zoom out, zoom in, fit (show all of the drawing) and show the actual size (100%), and SHALL show the scale.
- **DGM-002** With the pane focused, `+` and `-` SHALL zoom, `0` SHALL fit, `1` SHALL show the actual size and arrow keys
  (in a graph: Shift and arrows) SHALL pan.
- **DGM-003** A drag SHALL pan, a double click SHALL fit, Ctrl or Cmd with the wheel or a pinch SHALL zoom.
- **DGM-004** New data of the same drawn size SHALL keep the zoom and pan; otherwise the graph view SHALL fit, and the
  diagram view SHALL show the first look of `DGM-006`.
- **DGM-005** Zoom and pan SHALL NOT report events; the host can read the scale. This deviates from `RKA-065`: like the
  scroll position of a document, the view is no state that a host keeps.
- **DGM-006** The first look of the diagram view SHALL show all of the drawing where its scale is then at least the
  `first_look` of `interfaces.toml`. Otherwise it SHALL have that scale and show where the drawing begins (`first_look_at`),
  and the user reaches the rest by panning. It SHALL follow the size of the pane until the user zooms, pans or fits;
  from then on the view SHALL be the user's, and a fit SHALL show all of the drawing, however small.

## Diagram view

- **DGM-010** The view SHALL draw the Mermaid text with Rune's renderer in the colors of the `Kit`.
- **DGM-011** Text longer than `diagram_bytes` (262,144 by default) SHALL be refused with `limit_exceeded` before it is
  parsed, and so SHALL a text with a line whose layout costs far more than its length, with the limit name
  `paragraph_effort`. This second limit is fixed; a line of 5,000 characters in any script stays below it. The view then
  keeps what it showed.
- **DGM-012** If Rune cannot draw the text, then the view SHALL say why in the words of `Messages` and SHALL show the
  text, unchanged and readable, building only the lines in view.
- **DGM-013** The drawing SHALL have the host's title, or a name from `Messages`, and the host's description and the
  text as its accessible description.
- **DGM-014** Loading and failed data SHALL show the presets of `navigation-and-states`; empty text the empty preset.

## Graph view

- **DGM-020** The view SHALL show nodes at the positions of the host and a line with an arrow for each link. Where the
  nodes stand in rows and columns, no line SHALL run along another one, and a line SHALL go around the nodes in its way. The view
  SHALL NOT change the host's data; where editing is on, it proposes changes (`DGM-030`).
- **DGM-021** An identity that occurs twice SHALL be refused with `duplicate_id`, a link to an unknown node with
  `unknown_id`, a position that is not finite with `non_finite`, and one beyond 10,000,000 with `invalid_domain`; the view then keeps what it showed.
- **DGM-022** A press on a node or on the middle of a link SHALL select it. Each change of the selection by the user
  SHALL report one event; Enter, or a press on the selected one, SHALL report one activation.
- **DGM-023** By keyboard: from a node, Right and Left select its first outgoing or incoming link; from a link, Up and
  Down select the next link of the same node, Right its target and Left its source. Home and End select the first and
  last node; from a node, Up and Down select the previous and next node; Escape clears. A newly selected item SHALL be brought into view and announced.
- **DGM-024** A list SHALL name the selected node with the nodes it links to and from, and its neighbours in the
  host's order, in pages; a press selects.
- **DGM-025** A node or link with an error SHALL differ by a sign and its name, not only by color.
- **DGM-026** The view SHALL build only nodes and links near the pane, at most 1,000 nodes and 2,000 links, and SHALL
  say when it left some out. The work to find them SHALL depend on what is near the pane.

## Editing a graph

- **DGM-030** WHERE the application asks for editing, `GRE-010` to `GRE-012`, `GRE-021` to `GRE-029`, `GRE-032`,
  `GRE-033` and `GRE-040` of `graph-editing@v1` SHALL hold for the graph view, with its nodes as the parts. WHERE it
  does not, the view SHALL behave as without this section.
- **DGM-031** WHILE a node is dragged, its lines SHALL follow. WHEN it comes near the row or column of another node, it SHALL
  stand in that row or column, so that lines run straight.
- **DGM-032** A link that the user draws SHALL not lead to its own node, and SHALL not repeat one that is there.
- **DGM-033** The user SHALL be able to select a link by a press on any part of its line, and to name and delete it.
- **DGM-034** The user SHALL be able to give a node a second line together with its name. A new node SHALL be linked from the
  selected one and stand at a free place beside it, or near the middle of the pane where none is selected.
- **DGM-035** WHEN a node is deleted, its links SHALL go too, and one undo SHALL bring back all of them.
- **DGM-036** WHILE editing is on, an empty graph SHALL show the pane and the buttons instead of the preset.
- **DGM-037** WHILE editing is on, a double press on the ground SHALL still fit, and a drag there SHALL still pan.
- **DGM-038** A change that leads beyond `edited_most`, or to data that `DGM-021` refuses, SHALL be refused as a whole. An
  undo SHALL bring back what the application gave, also beyond these limits.

## Quality

- **Security (resistance):** text above 262,144 bytes is refused before it is read (`DGM-011`).
- **Performance efficiency (resource use):** at most 1,000 nodes and 2,000 links are built, whatever the size of the graph
  (`DGM-026`).
- **Interaction capability (accessibility):** 100 % of the nodes and links can be reached by keyboard (`DGM-023`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** Mermaid text may come from anyone. *Denial of service:* it is
bounded before parsing (`DGM-011`); Rune bounds items (400) and nesting (8). *Tampering:* the views change no data; a proposed
change is checked as a whole before it counts (`DGM-038`).
*Information disclosure:* errors hold limits, positions and identities, never the text (`RKA-060`). Rune's native
renderer loads nothing and runs no script; links and `click` statements are not followed. On the web, Rune fetches its
own renderer module from the address that the host sets. Graph data is the host's and keeps its class.
