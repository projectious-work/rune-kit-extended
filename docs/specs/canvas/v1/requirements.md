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

## Connectors

- **CNV-120** WHEN the end of an arrow is set down on an element or within reach of its edge, the canvas SHALL attach
  the end to that element and remember the point as shares of the element's box before it is turned; within a tenth of
  the middle, it SHALL remember the middle. Lines, pen lines and locked elements SHALL not be held.
- **CNV-121** WHERE several elements lie under the end, the canvas SHALL take the smallest one that is not covered by
  a filled element, a text, a picture or an object. A frame SHALL be held at its edge only.
- **CNV-122** The canvas SHALL end an attached arrow where it meets the edge of the element on its way to the
  remembered point, with the room of the attachment before the line of the edge, for turned elements and round corners
  too. An arrow that comes from inside the element SHALL end at the remembered point.
- **CNV-123** WHEN an element is moved, turned or resized, the canvas SHALL move the ends of all arrows attached to
  it, and leave all other arrows as they are.
- **CNV-124** WHILE the ends of an arrow follow, the canvas SHALL keep the points between them where they are.
- **CNV-125** WHERE two joined elements stand too close to each other for the room before both edges, the canvas SHALL
  make that room smaller, so that the arrow keeps its direction.
- **CNV-126** WHERE several arrows join the same two places, the canvas SHALL keep the first one and lead the others
  beside it, 14 points apart, whichever way they point.
- **CNV-127** WHERE both ends of an elbow arrow hold on to the same element, the canvas SHALL lead it around the
  element from one side to another. `loop_out` SHALL do the same for a straight or curved arrow of two points.
- **CNV-128** The canvas SHALL lead an elbow arrow in level and upright parts around the two elements at its ends,
  with as few corners as possible. It SHALL leave an element at the side nearest to the remembered point, or at any
  side if that point is near the middle.
- **CNV-129** WHEN the user moves a part of an elbow arrow, the canvas SHALL keep that part in its place each time it
  finds the way again, until the user frees it or the way no longer needs it.
- **CNV-130** WHEN the user grows a shape at a side, the canvas SHALL add a shape of the same form, size and look
  without text at that side, joined by an elbow arrow, and give each further one a free place in turns on both sides.
  For an element that is no shape it SHALL change nothing and report an error.
- **CNV-131** The canvas SHALL name the nearest element at a side that an arrow joins with a given one, so that the
  keyboard can walk along a flow chart.
- **CNV-132** The canvas SHALL let points of a line be added, moved and removed. It SHALL keep at least two points,
  keep a closed line closed, and let go of an attachment whose end is removed or replaced. It SHALL refuse this for
  the inner points of an elbow line.
- **CNV-133** The canvas SHALL give finite points for elements without a size, elements at the farthest places and
  numbers of parts that do not exist, and SHALL not panic. At most 16 parts of one arrow stay in place.
- **CNV-134** The user SHALL be able to draw an elbow arrow with one drag or two presses, to move its parts by a
  handle in the middle of each, and to move its two ends.

## Files, clipboard and library

- **CNV-140** WHEN a drawing is written as an Excalidraw file and read again, it SHALL be the same drawing, with exact
  places and points.
- **CNV-141** The text for the clipboard SHALL be one that Excalidraw takes, and SHALL hold no ground.
- **CNV-142** The label of a shape or a line SHALL be written as a text in its container, as Excalidraw does.
- **CNV-143** The system SHALL read drawings that Excalidraw wrote.
- **CNV-144** WHERE a file holds something that the canvas does not know, the system SHALL name it and read the rest.
  WHEN such a text is pasted, the host SHALL get the names.
- **CNV-145** WHEN one of the canvas's own shapes was moved or resized in Excalidraw, it SHALL still be that shape.
- **CNV-146** Arrows of older files SHALL aim at the middle of what they join, or beside it as the file says.
- **CNV-147** The system SHALL refuse a text beyond the limits before it reads its elements, SHALL take only the bytes
  of pictures as pictures, and SHALL give a drawing or an error for every spoiled text. An error SHALL repeat nothing
  of the text.
- **CNV-148** WHEN a library is written and read again, it SHALL be the same.
- **CNV-149** The system SHALL read Excalidraw libraries of both versions.
- **CNV-150** A library SHALL hold at most 1,000 pieces and 20,000 elements; a refused change SHALL leave it as it
  was.
- **CNV-151** The library SHALL bring a set of own pieces to start with.

## The look of elements

- **CNV-180** WHEN a change of the look is applied to an element, the system SHALL change the element only if its kind
  has that property, and SHALL leave everything else of the element as it was.
- **CNV-181** WHEN a width, a size of letters or an opacity is beyond its limits, the system SHALL take the limit; IF
  the number is not finite, THEN the system SHALL change nothing.
- **CNV-182** The system SHALL give, for each property, the value that all elements that have it share, or say that
  the values differ, or say that none of the elements has it.
- **CNV-183** WHILE an element is locked, the system SHALL keep its look, and SHALL leave it out of the shared values.
- **CNV-184** WHEN a change is applied to several elements, the system SHALL name those that are now different, so
  that a change of nothing makes no step to undo.
- **CNV-185** The system SHALL offer an act on the chosen elements only where their number and state allow it:
  aligning and grouping from two, even distances from three, ungrouping for members of a group; WHILE one of them is
  locked, only copying and locking; WHILE all of them are locked, only copying and unlocking.
- **CNV-186** WHEN a text is read as a color, the system SHALL accept three or six hexadecimal digits with or without
  `#`, and SHALL refuse every other text without reading a long one to its end.
- **CNV-187** WHEN the user presses a choice of the panel, the system SHALL report exactly one change.
- **CNV-188** The panel SHALL show only the properties and acts that the chosen elements have.
- **CNV-189** WHERE the values of a property differ or are none of the choices, the panel SHALL mark no choice and
  SHALL say so in words, also in the name for assistive technology.
- **CNV-190** WHEN the user types a color of their own, the panel SHALL use it on Enter or by its button only; IF the
  text is no color, THEN the panel SHALL say how one is typed; WHEN the user presses Escape or chooses other elements,
  the panel SHALL use nothing.
- **CNV-191** WHILE the user drags the opacity, the panel SHALL report previews; WHEN the drag ends, the panel SHALL
  report one change.
- **CNV-192** WHEN the user presses the start or the end of a line, the panel SHALL fold out all ends of lines with
  their signs, one group at a time.
- **CNV-193** The panel SHALL be usable by keyboard alone; within a group of choices the arrow keys SHALL move and
  choose.
- **CNV-194** WHEN the user presses a button to order, arrange, group, copy, lock or delete, the panel SHALL report
  that act and SHALL change nothing itself.
- **CNV-195** WHERE the device is used by touch, every target of the panel SHALL be at least 44 by 44 points; in a
  window of 360 points the panel SHALL open as a sheet from the bottom without scrolling sideways.

## Shapes, templates and their panel

- **CNV-280** The canvas SHALL offer at least 40 shapes beside the rectangle, the diamond and the ellipse, among them
  those of a flow chart, block arrows, speech bubbles, braces and brackets. Each shape SHALL have a name in files that
  is unique and leads back to the shape.
- **CNV-281** The edge of a closed shape SHALL fill its box in every proportion, go with the clock, and not cross
  itself. An open shape and the room of its label together SHALL fill its box.
- **CNV-282** The room of a label SHALL lie inside the edge of a closed shape. The inner lines of a shape SHALL lie
  inside its box.
- **CNV-283** IF the box of a shape has no width or no height, THEN its edge, its inner lines and its room SHALL still
  consist of finite numbers.
- **CNV-284** The box of an open shape SHALL be its whole box, not only that of its line. WHERE an open shape has a
  label, a press anywhere in its box SHALL hit it.
- **CNV-285** The canvas SHALL offer twelve templates: brainstorming, retrospective, Kanban, flow chart, mind map,
  user story map, customer journey, SWOT analysis, business model, week plan, decision matrix and organization chart.
  All elements of a template SHALL stand in one frame whose left top corner is the origin and whose name is the title
  of the template.
- **CNV-286** Each line of a template SHALL hold on to the two elements that it joins and end at their edges.
- **CNV-287** A template SHALL take all of its texts from the host. IF a text is longer than a canvas allows, THEN the
  template SHALL be refused with an error.
- **CNV-290** The panel SHALL offer each shape, each kind of object and each template exactly once, with a picture and
  its name. WHEN the user presses a tile, the panel SHALL report it to the host.
- **CNV-291** WHILE the search holds letters, the panel SHALL show the tiles of all kinds whose name or other words
  contain every word of the search, in upper or lower case, and say how many there are. WHEN the user presses Enter in
  the search, the panel SHALL report the first of them. WHEN the user presses Escape there, the panel SHALL end the
  search.
- **CNV-292** The arrow keys, Home and End SHALL go through the tiles in the lines in which they stand; Enter and the
  space bar SHALL take the current one. The tiles SHALL fill the width of the panel.
- **CNV-293** The canvas SHALL put each thing that the panel offers on the drawing in one step to undo and choose it.
  IF the drawing can only be read, THEN it SHALL refuse this.
- **CNV-294** WHERE no place is given, the canvas SHALL put a template to the right of everything that is there, and
  show it.
- **CNV-295** The panel SHALL show in light and dark themes, with German texts and at a width of 360 points, with
  tiles of at least 44 by 44 points and no tile outside of the panel.

## Slides, overview and reading order

- **CNV-320** The system SHALL offer every frame of a canvas as a slide, without an order of its own in reading order.
- **CNV-321** WHEN a slide is moved, the system SHALL keep the new order of all slides; frames that the deck does not
  know SHALL follow in reading order.
- **CNV-322** WHILE a frame is missing from the canvas, the deck SHALL keep its place and notes, until the host tidies
  the deck.
- **CNV-323** IF the notes of a slide exceed 20,000 bytes, or all notes 1,000,000 bytes, THEN the system SHALL refuse
  them and keep the former ones.
- **CNV-324** WHERE a slide is left out, a presentation SHALL pass over it, unless it is started at this slide.
- **CNV-325** The reading order SHALL go through rows from the top and columns from the left, within each other; boxes
  that nothing separates SHALL be read from the top.
- **CNV-326** The way through a canvas SHALL hold each frame followed by what the frame holds, then what stands
  outside of all frames.
- **CNV-327** The way SHALL keep the elements of a group together, and place a line after the element that it starts
  from, or else ends at, with the texts of both ends.
- **CNV-328** The way SHALL join lines drawn by hand that follow each other to one stop, and give the stop after and
  before each element.
- **CNV-329** Names of stops SHALL be on one line and at most 200 letters long. The way SHALL be made anew only when
  the canvas or the deck changes.
- **CNV-330** WHILE a presentation runs, the arrow keys, Page Up, Page Down, Space, Enter, Backspace, Home and End
  SHALL move through its slides, and Escape SHALL end it and give the focus back. Each slide SHALL be announced.
- **CNV-331** WHEN the slide is pressed or swiped, the presentation SHALL go on, or back where the left third is
  pressed or the swipe goes to the right.
- **CNV-332** WHILE the laser pointer is on, a press SHALL draw a trail that fades within half a second, and SHALL not
  change the slide.
- **CNV-333** WHERE the notes are on, the presentation SHALL show the notes of the slide, and beside it the next slide
  where the window has room. A screen reader SHALL get the texts of the slide in reading order.
- **CNV-334** The overview map SHALL show the whole drawing and a frame around the visible part, in the proportions of
  the drawing.
- **CNV-335** The map SHALL draw at most 2,000 elements, the largest ones, and compute them anew only when the canvas
  changes.
- **CNV-336** The list of slides SHALL choose a slide with the arrow keys or a press, and move it with Alt and an
  arrow key, buttons, or by dragging with a mouse.
- **CNV-337** WHEN the user leaves the field for notes, the system SHALL report changed notes as one change.
- **CNV-338** WHEN the frame on the map is dragged, the view SHALL follow the pointer evenly; a press elsewhere on the
  map SHALL bring that place to the middle; the arrow keys SHALL move the view by a quarter.
- **CNV-339** The list of contents SHALL show the way through the canvas, build only the rows near the view, and lead
  to each element by key and press.

## Panels

- **CNV-056** The view SHALL have panels to insert things, for the look, the contents and the slides, which the toolbar and keys
  open. WHEN the user takes a thing from the panel, it SHALL be chosen, and the keys SHALL belong to the drawing again.
- **CNV-057** A small map SHALL show the whole drawing and which part of it shows. Page Up and Page Down SHALL go through the
  elements in the order in which one reads them, and Alt with an arrow key along an arrow.
- **CNV-058** WHILE a presentation runs, the elements SHALL be drawn in it only, without frames and handles, and WHEN it ends, the
  drawing SHALL show the frame at which it ended.
- **CNV-059** WHERE the view is narrower than 640 points, a panel SHALL stand below the drawing, one at a time. WHERE two have no
  room beside the drawing, the one before SHALL close.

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
