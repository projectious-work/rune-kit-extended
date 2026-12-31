# graph-editing: requirements (feature, v1)

Normative, *EARS* style. IDs `GRE-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them. A *part* is an entry of a hierarchy, a node of a network, or a system or group of a topology.

## Changes and history

- **GRE-010** Each accepted change SHALL give the change that takes it back. Taking it back SHALL restore every part,
  link, name, state and place, also of what was deleted together with something else.
- **GRE-011** If one piece of a change does not fit, then the model SHALL refuse the whole change with a code and
  SHALL stay as it was. The limits of the three models SHALL hold for changes too, and a name SHALL have a limit.
- **GRE-012** `NED-015` SHALL hold for the history of these three models too.
- **GRE-013** WHEN the application takes a new report into a topology, the states SHALL change, the changes of the
  user SHALL stay, and it SHALL be no step. WHEN an undo brings a system back, the application SHALL be able to take
  the last report again, so that the state of the system is not an old one.
- **GRE-015** WHILE a network is edited, the groups that were there SHALL keep their colors.

## Editing in the views

- **GRE-020** WHERE the application does not ask for editing, the views SHALL behave as if this specification did not
  exist.
- **GRE-021** Each action of the user SHALL propose one change to the application. WHEN the application does not make
  it, the view SHALL show what was there and SHALL say so to assistive technology.
- **GRE-022** WHILE the user drags a part, the view SHALL mark where it would land and SHALL say it in words. A drop
  where the model refuses it, or at a place that changes nothing, SHALL propose nothing.
- **GRE-023** WHERE the user drags with a finger, only the selected part SHALL move; elsewhere the finger SHALL move
  the picture.
- **GRE-024** Everything that a drag can do SHALL also be possible with buttons and with the keyboard. The target
  SHALL be choosable from a list with a search and by a press in the drawing, and only targets that fit SHALL be
  offered.
- **GRE-025** A double press, F2 or a button SHALL open a field for the name in place. Enter or a press beside it
  SHALL take the name, and Escape SHALL leave the old one.
- **GRE-029** WHILE editing is on, a double press SHALL give a name, and Enter SHALL still open what is selected in the
  application.
- **GRE-026** WHEN a change is made, the picture SHALL not jump: what the change is about, or what it lands at, SHALL
  keep its place in the pane.
- **GRE-027** WHEN something is deleted, a part that is still there SHALL be selected, or the view SHALL report that
  nothing is.
- **GRE-028** WHILE something is held near the edge of the pane, the picture SHALL follow.

## Hierarchies

- **GRE-030** A drop on an entry SHALL put the dragged one with all below it below that entry. A drop at an edge
  SHALL put it before or after that entry. An entry SHALL not go below itself.
- **GRE-031** The user SHALL be able to add an entry below the selected one or at the top, and to delete an entry with
  all below it.

## Networks

- **GRE-032** A dragged node SHALL stay where it is dropped, and no other node SHALL move. Another arrangement SHALL
  keep the nodes and links that the user made.
- **GRE-033** The user SHALL draw a link from a handle beside the selected node to another node, and SHALL be able to
  remove a link.

## Topologies

- **GRE-034** A drop on a group SHALL put a system or group into it, and a drop beside all groups SHALL take it out. A
  group SHALL not go into itself, and nothing SHALL go into a group that it is connected with.
- **GRE-035** The user SHALL be able to draw, name and delete connections.
- **GRE-036** The state of a system or connection that the user adds SHALL be unknown until the application says
  otherwise.

## Quality

- **Interaction capability (accessibility):** 0 changes need a drag (`GRE-024`).
- **Interaction capability (operability):** in a window of 390 points every button is in the line or in its menu, and
  no box leaves the window (`GRE-040`).
- **Reliability (fault tolerance):** of 9,000 random changes for each model 0 leave a trace after they were refused
  (`GRE-011`).

- **GRE-040** The line of buttons SHALL put into a menu what does not fit, and the boxes for a name and a target SHALL
  stay in the pane. In a narrow view the line SHALL stand below the drawing.

## Security and data

Names are data of the application; they are held in memory only and drawn as plain text. *Tampering:* each change is
checked by the model before it counts (`GRE-011`), also one that did not come from the view. *Denial of service:*
parts, links, names and steps have limits (`GRE-011`, `GRE-012`). The application decides who may edit (`GRE-020`,
`GRE-021`). No secrets, authentication or cryptography.
