# canvas: requirements (feature, v1)

Normative, *EARS* style. IDs `CNV-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Drawing

- **CNV-001** The user SHALL be able to draw rectangles, diamonds, ellipses, arrows, lines, lines by hand, texts and frames,
  and to put pictures on the canvas that the host gives.
- **CNV-002** The drawing SHALL be a value that the host can read, compare, store and hand back. The library SHALL store
  nothing and open no file and no connection.
- **CNV-003** WHEN an element with attached lines is moved, changed in size or turned, their ends SHALL stay on its edge. WHEN
  it is removed, the lines SHALL stay where they are.
- **CNV-004** The system SHALL refuse more than 20,000 elements, 10,000 points of a line, 20,000 bytes of a text, 64 million
  bytes of pictures, and places that are not finite or farther than 1 million points. A refused change SHALL leave the
  drawing as it was.
- **CNV-005** WHEN several elements are added and one of them is refused, the system SHALL add none.

## View

- **CNV-012** Dashed lines SHALL keep the length of their dashes around corners.
- **CNV-020** WHILE the scale changes, the point below the pointer or between the fingers SHALL stay where it is.
- **CNV-021** The first look SHALL show the whole drawing, at most at life size. From the first press on, the ground SHALL move
  only when the user or the host moves it.
- **CNV-022** Only elements that show SHALL be built.
- **CNV-053** The space bar and the middle button of the mouse SHALL move the drawing with every tool.

## Choosing and changing

- **CNV-031** WHEN a side or corner is dragged, the opposite one SHALL stay where it is, also of a turned element.
- **CNV-032** WHILE Shift is held, a change of size SHALL keep the proportions, and WHILE Alt is held, the middle.
- **CNV-040** A shape SHALL be drawn from corner to corner and be chosen then. The tool SHALL go back to choosing, unless the
  user keeps it.
- **CNV-041** WHEN the user presses without a drag, the system SHALL set down a shape of the usual size.
- **CNV-042** Each completed gesture SHALL be one step for undo and redo. A gesture that is called off SHALL change nothing.
- **CNV-043** A line SHALL go on from press to press until a double click, Enter or Escape ends it.
- **CNV-044** The middle between two points of a line SHALL become a point when it is dragged, and a point SHALL go away when it
  is dragged onto a neighbor.
- **CNV-045** The eraser SHALL take every element that its way touches, with its group, and SHALL miss none between two reports
  of the pointer.
- **CNV-046** A group SHALL be chosen as a whole, until a double click goes into it.
- **CNV-047** WHEN a text without letters is left, it SHALL go away. A shape SHALL grow with its label.
- **CNV-048** WHILE Alt is held, a drag SHALL move a copy. A band SHALL choose what it holds.
- **CNV-049** Locked elements and a canvas that is only read SHALL NOT change.
- **CNV-050** A copy SHALL keep its groups and attachments to each other, and SHALL have names of its own.

## Objects

- **CNV-051** An object SHALL take input only while the user is in it, which begins with a double click or Enter and ends with
  Escape or a press elsewhere. A text that is being written in it SHALL be kept then.
- **CNV-054** The host SHALL be able to put any view of its own on the canvas. WHILE the user is in it, a drag SHALL be for that
  view and SHALL NOT move the element.

- **CNV-055** WHEN the user undoes a step while they are in an object, they SHALL stay in it as long as it is there.

## Look and use

- **CNV-052** Letters in each named color SHALL have a contrast of at least 4.5:1 on the ground and on the area of the same
  color, light and dark.
- **CNV-060** Distances, colors and type SHALL come from the design layer, texts from `CanvasMessages`. WHERE the device is used
  by touch, every control SHALL be at least 44 by 44 points. The toolbar SHALL fit into 360 points.
- **CNV-061** Every act SHALL work with the keyboard: a letter takes each tool, Enter sets down a shape in the middle or
  writes, Page Up and Page Down go through the elements, arrow keys move, Ctrl with an arrow key adds a connected shape. A
  list SHALL show all keys.
- **CNV-062** Assistive technology SHALL get each element with its kind, its text and its place, and SHALL be told what was
  chosen and removed.
- **CNV-063** The export SHALL hold the whole drawing as a picture, and its elements as rows.

## Links

- **CNV-070** WHEN the user opens the address of an element, the host SHALL get it. The library SHALL follow no address.

## Quality

- **Interaction capability (accessibility):** 0 acts need a drag (`CNV-061`).
- **Performance efficiency:** the work for a frame grows with what shows and not with the drawing (`CNV-022`).

## Security and data

*Denial of service:* `CNV-004`, before a drawing is stored. *Spoofing:* an address in a drawing goes to the host, which decides
(`CNV-070`). *Information disclosure:* a picture that no element uses can be dropped before saving; the host does so when
what was removed must not go on.

**Data and class:** a drawing, possibly with texts about people; class set by the host. It is held in memory only.
**Secrets, authentication, cryptography:** none.
