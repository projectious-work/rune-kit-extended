# network-layouts: requirements (feature, v2)

Normative, *EARS* style. IDs `NWL-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Arrangements

- **NWL-010** An arrangement SHALL give each node a place of its own in which it covers no other node, and SHALL give
  no negative coordinate.
- **NWL-011** WHERE nodes stand in layers, each link that closes no cycle SHALL lead to a later layer, and no line
  SHALL cross a node that is not at one of its ends.
- **NWL-012** WHERE nodes stand in layers, a chain SHALL be a straight line, and links SHALL cross only where no other
  order that the search finds avoids it.
- **NWL-013** WHERE nodes attract each other, linked nodes SHALL on average stand nearer to each other than nodes
  without a link.
- **NWL-014** If data hold more than the limits, an identity twice, a link to an unknown node or a size that is no
  positive finite number, then the model SHALL refuse them with a code.
- **NWL-015** The work SHALL be divisible into steps, so that an application can show frames between them. The same
  data SHALL give the same places, in one go or in steps.
- **NWL-016** Every arrangement SHALL end for every graph within the limits, whatever its shape.

## Exploring

- **NWL-020** WHEN the user presses a node, the view SHALL select it and report that once. A double press SHALL report
  that the node is opened.
- **NWL-021** The arrow keys SHALL go to the nearest node in their direction. Enter SHALL open the selected node,
  Escape SHALL clear the selection, and each node SHALL be reachable by keyboard.
- **NWL-022** WHEN the user types in the search field, the view SHALL list and emphasize the nodes whose names contain
  the text, whatever the case of its letters. Enter SHALL go to the next of them.
- **NWL-023** The list SHALL name what the selected node is linked with, with the direction of each link. Its entries
  SHALL be buttons with the names of the nodes.
- **NWL-024** WHILE a part of the network is out of view, an overview map SHALL show the whole and the part in view,
  if there is room for it. The user SHALL be able to switch it on and off.
- **NWL-027** WHERE the application says that data load, are missing or failed, the view SHALL show that in place of
  the network.
- **NWL-028** WHEN the application gives a new network, the selection SHALL stay if its node is still there.
- **NWL-031** WHERE nodes and links are open to editing, a double press and a drag SHALL do what `graph-editing@v1`
  says instead of `NWL-020`.
- **NWL-032** The application SHALL be able to arrange a network again as it is, and SHALL be able to do that in steps
  as `NWL-015` says.
- **NWL-029** A group SHALL be told by its color and by a second sign or its name.

## Quality

- **Performance efficiency (capacity):** a network of 10,000 nodes builds fewer than 1,000 elements (`NWL-025`).
- **Performance efficiency (time behaviour):** with 10,000 nodes linked to one that is far larger, a step of
  the arrangement by forces compares fewer than 1,000,000 of the 50,000,000 pairs of nodes (`NWL-015`).
- **Interaction capability (accessibility):** 0 nodes are reachable by pointer only (`NWL-021`, `NWL-023`).

- **NWL-025** The view SHALL draw nodes and links without an element for each, and SHALL show names only where there
  is room.
- **NWL-030** With up to 300 nodes in the network, each node SHALL show at least 8 points wide at every scale. Links
  SHALL be quieter than the nodes, and arrow heads SHALL show at the selected node, and from 35 percent of the natural
  size where at most 400 links are in view.
- **NWL-026** A refused network SHALL leave the one that shows as it is.

## Security and data

Names and groups are data of the application; they are held in memory only and drawn as plain text. *Denial of
service:* nodes and links have limits (`NWL-014`), every arrangement ends (`NWL-016`), and few elements are built
(`NWL-025`). No secrets, authentication or cryptography.
