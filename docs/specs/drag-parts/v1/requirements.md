# drag-parts: requirements (feature, v1)

Normative, *EARS* style. IDs `DRP-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which prevails for
them. `EDB-030` to `EDB-035` of `edit-beside@v1` hold for every drag here.

## Every drawing

- **DRP-001** WHEN the user drags a part with a place, or moves it with Alt and an arrow key, the change of the text SHALL be one
  range of bytes that gives this part its new place. Comments and all other lines SHALL stay as they are, except where a requirement
  below names them.
- **DRP-002** The result of a change SHALL be a text that can be read. IF there is none, THEN no change SHALL be given.
- **DRP-003** WHILE a part is dragged, the view SHALL show where it will stand, in the steps in which it moves.
- **DRP-004** WHILE a part is held near an edge of the pane, each move of the pointer SHALL pan the drawing, and the part SHALL stay
  below the pointer.
- **DRP-005** What the drawing does not give a place SHALL not be movable.

## Parts with a place

- **DRP-010** In Petri nets, commutative diagrams and Feynman diagrams, a drag SHALL change the column and the row. WHERE others
  have no place in the text, the drag SHALL write the one at which they stand, so that they stay. A Petri net of which no part has a
  place SHALL stay arranged by the library, as an automaton does.
- **DRP-011** In a commutative diagram, a part SHALL be able to stand between two columns or rows.
- **DRP-020** In a circuit, a part SHALL move by whole points of the grid. What was connected with one of its ends SHALL still be
  connected with it, whatever it consists of.
- **DRP-021** WHERE one wire and nothing else ends at an end of the part, this wire SHALL follow it. Otherwise a new wire SHALL lead
  from the old place to the new one. A wire without a length SHALL leave the text.
- **DRP-022** A way with right angles SHALL avoid the ends of other parts and wires where there is such a way.
- **DRP-030** A part of a logic diagram SHALL be able to have a column and a row. Row 0 SHALL be that of the topmost part as the
  library arranges all of them.
- **DRP-031** A part without a place SHALL stand where it stands if no part has one. Wires SHALL run around parts where a column has
  room.
- **DRP-032** A drag SHALL give a place only to the part that was dragged. A place SHALL not change any value, also not in a
  diagram that feeds back.
- **DRP-040** In a figure, a point whose place is given SHALL move in steps of 1, 2 or 5 times a power of ten that are at least four
  points wide. The text SHALL get no more digits than its numbers and the step have.
- **DRP-041** What is constructed from a point SHALL follow it. IF a construction would have no result, THEN the point SHALL stay.

## Parts that belong to another one

- **DRP-050** The user SHALL be able to drop an entry of a diagram of sets on each other region, and on what is outside of the sets if
  there is a frame. The entry SHALL go to the end of the line of that region; a line that is missing SHALL be added, and one that says
  nothing any more SHALL go.
- **DRP-051** The user SHALL be able to drop a concept of a mind map on another one. It SHALL hang there as the last one, with all that
  hangs on it. It SHALL not go onto itself, onto what hangs on it, or onto the one on which it hangs.
- **DRP-052** WHILE such a part is dragged, the part on which it would land SHALL stand out. A drop elsewhere, also
  where the part belongs already, SHALL change nothing.
- **DRP-053** With Alt and an arrow key the part SHALL go to the nearest possible one in that direction. Every region SHALL be
  reachable so.
- **DRP-054** After a drop the same part SHALL be selected, unless another one has the same name.

## The editor

- **DRP-060** WHEN the user ends a line with Enter, the next line SHALL begin with the same space as this one, as one step of undo.
  With more than one caret the field SHALL do what it does without this.

## The gallery

- **DRP-070** On the pages for state machines, circuits, geometry and sets, mind maps, diagrams and proofs, and Feynman diagrams each
  example with such parts SHALL be changed by a drag.
- **DRP-071** The line below the drawing SHALL say what was moved, or that it cannot go there.

## Quality

- **Interaction capability (operability):** each drag has a way with keys, and works with a finger at 360 points (`DRP-001`, `DRP-053`).
- **Reliability (fault tolerance):** 0 drags lead to a text that cannot be read (`DRP-002`).

## Security and data

Texts may come from others. They are held in memory only. *Denial of service:* columns and rows of logic diagrams have limits, and the
search for a way of a wire tries a fixed number of ways. No secrets, authentication or cryptography.
