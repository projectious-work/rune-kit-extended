# node-editor: requirements (feature, v1)

Normative, *EARS* style. IDs `NED-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Graph

- **NED-010** Two ports SHALL be linkable only if one is an output and the other an input, both carry the same content
  or one says nothing about it, the input has room, and the same link is not there yet. WHERE the graph allows no
  circles, a link that closes one SHALL be refused. A refusal SHALL have a code and a reason in words.
- **NED-011** Each accepted change SHALL give the change that takes it back. Deleting a node SHALL delete its links,
  and taking that back SHALL restore both.
- **NED-012** A copy SHALL hold the selected nodes and the links between them, with new identities.
- **NED-013** If a part of a change is refused, then the whole change SHALL be refused and the graph SHALL stay as it
  was.
- **NED-014** If kinds or ports have an identity twice or are more than the limits, then the model SHALL refuse them
  with a code. The same SHALL hold for nodes and links that a change adds.
- **NED-015** The history SHALL go back and forth through at least 200 steps. A new change SHALL drop the steps that
  were taken back.
- **NED-016** Arranging SHALL set the nodes in layers along their links, without covering one another, as one step.

## Editing

- **NED-020** WHEN the user drags nodes, the editor SHALL propose one change at the end of the drag.
- **NED-021** WHEN the user draws a link from port to port, the editor SHALL propose it if the ports fit and SHALL
  mark the ports that fit meanwhile.
- **NED-022** A panel SHALL offer moving, copying, deleting, linking and unlinking of the selected nodes with buttons,
  without dragging. Every link of a port SHALL be within reach there, page by page.
- **NED-023** WHEN the user presses a kind in the palette, the editor SHALL propose a node of it in view, beside those
  that are there.
- **NED-024** The keyboard SHALL select, move, copy, delete, undo and redo. Several moves in a row SHALL still each be
  a step of the host.
- **NED-025** Arranging SHALL be one button and one step. The overview map SHALL follow each change.
- **NED-026** The host SHALL own the graph. WHEN the host shows its history, the view SHALL show exactly that graph,
  so that what it refused disappears.
- **NED-029** WHEN a graph that does not fit is first shown, the view SHALL start at its upper left corner at 85
  percent of the natural size or more, and at the natural size on a phone.
- **NED-027** WHERE the editor is read only, it SHALL show, zoom and select but propose no change.

## Quality

- **Performance efficiency (capacity):** 500 nodes with 32 ports each and 1,000 links build fewer than 6,000
  elements (`NED-028`).
- **Interaction capability (accessibility):** 0 changes need a drag (`NED-022`).

- **NED-028** The largest graph SHALL be shown and usable, and in a window of 390 points the drawing SHALL keep room.

## Security and data

Names of nodes are data of the application; they are held in memory only and drawn as plain text. The editor runs
nothing that a graph describes. *Tampering:* each change is checked by the model before it counts (`NED-010`,
`NED-013`), also one that did not come from the view. *Denial of service:* kinds, ports, nodes, links and steps have
limits (`NED-014`, `NED-015`). No secrets, authentication or cryptography.
