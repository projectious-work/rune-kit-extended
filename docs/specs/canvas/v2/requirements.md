# canvas: requirements (feature, v2)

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
- **CNV-021** The first look SHALL show the whole drawing, at most at life size, or its first frame where the whole would be
  shown at less than 30 percent. From the first press on, the ground SHALL move only when the user moves it.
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

## Sort, turn and find

- **CNV-064** The user SHALL be able to turn what is chosen into another kind of element, notes into a table and a table into
  notes. The texts SHALL stay, and it SHALL be one step to undo.
- **CNV-065** The user SHALL be able to lay out what is chosen in a row, a column or a grid, and to sort it into piles by
  color, tag or author.
- **CNV-066** WHEN the user looks for words, the system SHALL list the elements that hold them, also in tables, lists, cards
  and mind maps, say how many there are, and show the one that the user picks.
- **CNV-067** The library SHALL be a panel beside the drawing. The host SHALL store its file; the system SHALL tell it when it
  has changed.
- **CNV-068** WHEN the user pastes lines as notes, each line SHALL become one; as a mind map, the depth of a line SHALL give
  its place.
- **CNV-069** WHEN an element comes to lie in a frame or leaves it, it SHALL belong to that frame, or to none, from the same
  step on.
- **CNV-073** WHEN the user clicks a point within a line twice, it SHALL go away. WHEN they do so on a part of an elbow line
  that they had moved, the part SHALL find its place itself again.
- **CNV-074** WHEN an arrow starts and ends at the same element, it SHALL go around its corner.
- **CNV-075** Each shape of the list SHALL grow until its label fits.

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
- **CNV-285** The canvas SHALL offer the templates of `CNV-380`, each made of elements that the user can change.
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

## Strokes and heads

- **CNV-100** The same element SHALL have the same strokes each time, wherever it stands and however it is turned.
  Another seed SHALL give others.
- **CNV-101** WHERE the look is by hand, edges SHALL be drawn twice, wavering at most 3 points beside their way with a
  calm hand and 8 points with a quick one.
- **CNV-102** WHERE the look is with a ruler, edges SHALL be exact.
- **CNV-103** Round corners of a rectangle and a diamond SHALL have a radius of a quarter of the shorter side, at most
  32 points, and SHALL stay within the shape.
- **CNV-104** WHILE an element changes its size, the waves of its lines SHALL stay where they are.
- **CNV-105** Dashed and dotted edges SHALL be drawn once, so that their gaps stay open.
- **CNV-106** Every hatching SHALL stay within the edge of the area, also where the edge has dents. A zigzag SHALL be
  one line where the area has none.
- **CNV-107** WHEN the edge of a filled area crosses itself, the area SHALL be drawn as parts whose edges do not.
- **CNV-108** Each head SHALL point along the end of its line, and the line SHALL stop before a head that is an area
  or its edge. Heads SHALL have no dashes.
- **CNV-109** A head SHALL follow the end of a curve or of an elbow, and SHALL take at most half of the line, or two
  fifths where there are two.
- **CNV-110** A pen line SHALL be wider where the pen is pressed harder. WHERE the device reports no pressure, it
  SHALL be wider where the hand is slower than before.
- **CNV-111** WHILE a pen line is drawn, what was drawn before SHALL stay as it is.
- **CNV-112** No area of a pen line SHALL cross itself.
- **CNV-113** A press of the pen SHALL be a dot. A dashed or dotted pen line SHALL have one width.
- **CNV-114** WHEN a pen line ends within 8 points of its start and has a fill, the area that it goes around SHALL be
  filled.
- **CNV-115** An element at the limits of a drawing SHALL have at most 300,000 points and 10,000 strokes.
- **CNV-116** Elements without a size, without points, or with places that are not finite SHALL give finite strokes or
  none, and SHALL not fail.
- **CNV-117** The strokes of 1,000 mixed elements SHALL be found in at most 50 milliseconds in a release build.
- **CNV-118** WHERE the lines in view need more work than one picture may take, the canvas SHALL draw the elements that need the
  most as plain shapes and as lines with few corners, without the signs of a hand, until less is in view. The drawing itself
  SHALL stay as it is, and so SHALL what the user can do with these elements.

## Tables

- **CNV-220** A table SHALL have between 1 and 500 rows, between 1 and 50 columns, at most 4,000 cells and at most
  1,000,000 bytes of text; if a change would exceed a limit, then the table SHALL stay as it was.
- **CNV-221** WHEN rows or columns are inserted, removed or moved, the table SHALL keep the order, texts, looks and
  sizes of all others, and SHALL keep one row and one column at least.
- **CNV-222** WHEN cells are merged, the merged cell SHALL hold their texts one below the other; while a part of a
  merged cell remains, its text SHALL remain.
- **CNV-223** WHEN rows or columns are moved, the table SHALL move all that merged cells tie to them, and SHALL not
  place anything inside a merged cell.
- **CNV-224** The table SHALL read and write cells as text separated by tabs, with quotes around cells that hold tabs
  or line breaks, as Excel and Google Sheets put them on the clipboard; input over the limits SHALL be refused.
- **CNV-225** WHEN cells are pasted, the table SHALL grow by the rows and columns they need, and SHALL take apart
  merged cells they meet; a single text SHALL fill all chosen cells.
- **CNV-226** The user SHALL be able to set color, alignment and bold letters for all chosen cells at once, and to
  mark the first row and the first column as names.
- **CNV-227** The model SHALL turn sticky notes into a table that keeps their rows, columns, texts and colors, and a
  table into one sticky note for each cell with a text; each is one step.
- **CNV-228** Whatever sequence of changes is made, merged cells SHALL never overlap or leave the table, and covered
  cells SHALL be empty.
- **CNV-230** The table SHALL be readable on a light and on a dark ground, and its tools SHALL fit into a view 360
  points wide; tools SHALL keep their size at every scale of the canvas.
- **CNV-231** WHILE the user is in a table, the arrow keys SHALL go from cell to cell, with Shift choosing cells and
  with Alt moving rows and columns; Enter or a letter SHALL begin to write, Tab SHALL go to the next cell and add a
  row after the last one, Delete SHALL clear the chosen cells, and Escape SHALL end the writing first and then leave
  the table.
- **CNV-232** WHEN the user goes elsewhere while a cell is written, the table SHALL keep what was written; each
  written cell SHALL be one step to undo.
- **CNV-233** The user SHALL be able to drag the edges of rows and columns to change their size, the strips beside
  them to move them, and to press the strips at the end to add one; each SHALL also work without dragging, with the
  tools.
- **CNV-234** The tools SHALL act on all chosen cells, and a tool that would do nothing SHALL be disabled.
- **CNV-235** WHEN a clipboard text does not fit, the table SHALL stay as it was and SHALL say so to assistive
  technology.
- **CNV-236** WHEN the frame of a table is resized, its columns SHALL share the width and its rows the height, but no
  row SHALL be lower than its texts need.
- **CNV-237** The view SHALL build only the cells that show, and SHALL move the canvas so that the cell the keys go to
  is in view.

## Lists as table, board and timeline

- **CNV-240** A list SHALL show the same records as a table, as cards in columns or as bars on a time axis, in light
  and dark themes and at a width of 340 points. Without a choice of the user, the columns SHALL come from the first
  field with choices and the days from the first two fields with dates.
- **CNV-241** A field SHALL hold text, a number, a date, one of several choices, a person or a check. IF a value does
  not fit its field, THEN the list SHALL refuse it and stay as it was.
- **CNV-242** WHERE a list has sorts, its records SHALL stand in their order, the first sort first; records with equal
  values SHALL keep their order, and records without a value SHALL stand last.
- **CNV-243** A list SHALL show only the records that meet all of its filters, and say how many of them show.
- **CNV-244** A list SHALL form sections and columns from a field with choices, people or checks. All choices SHALL
  show, also those without records; records without a value SHALL have a group of their own.
- **CNV-245** WHEN the user moves a record to another column or section, the list SHALL set the value of that group
  and put the record at the chosen place, as one step to undo. No move SHALL lose a record.
- **CNV-246** WHEN the user changes the kind of a field, the list SHALL keep the values that can be read as the new
  kind.
- **CNV-247** WHEN the user removes a field or a choice, the list SHALL also remove the values, sorts, filters and
  groupings that used it.
- **CNV-248** The time axis SHALL cover the days of all records that show, with room around them, in days, weeks or
  months.
- **CNV-249** The list SHALL take a note or a card as a record, with its text, its person and its tags where the list
  has such fields.
- **CNV-250** A list SHALL hold at most 60 fields, 5,000 records, 20 rules and 4,000,000 bytes of text. IF a change
  exceeds this, THEN the list SHALL refuse it.
- **CNV-251** The list SHALL read numbers and dates as people write them in their language, and write them in the form
  of the theme.
- **CNV-252** Days SHALL count as in the Gregorian calendar, without a clock.
- **CNV-253** The parts of a layout SHALL not lie on each other, and each record that the filters let through SHALL
  have its place.
- **CNV-254** WHILE the user drags a card, it SHALL float at the pointer, and its place in the nearest column SHALL
  show. The card SHALL go there when it is let go.
- **CNV-255** WHEN the user drags a bar, both of its days SHALL move by whole days; when the user drags one of its
  ends, that day alone SHALL move, but not beyond the other.
- **CNV-256** WHEN the user drags across the line of a record without days, the list SHALL set its days to those that
  the drag covered.
- **CNV-257** WHEN the user drags a line of a table, the record SHALL go between the others or into another section.
  WHERE the list is sorted, lines SHALL not offer this.
- **CNV-258** Every change SHALL be possible with the keys alone: arrows choose, Enter writes, Alt with an arrow
  moves. IF a written text does not fit its field, THEN the field SHALL stay open and say so. Escape SHALL end the
  writing or what is open before it leaves the list. WHEN the user leaves the list, it SHALL keep what was written.
- **CNV-259** A list without fields SHALL offer to start with tasks, and a layout without the field that it needs
  SHALL offer to add it. A list SHALL grow with its records unless the user made it smaller than they need.

## Files, clipboard and library

- **CNV-140** WHEN the canvas writes a drawing as a file and reads it again, the drawing SHALL be the same, with every
  element, place, color and picture.
- **CNV-141** The canvas SHALL write what is copied as Excalidraw puts it on the clipboard, without a ground, and
  SHALL read both kinds of clipboard text that Excalidraw writes.
- **CNV-142** The file SHALL hold the label of an element as a text in its container, and the fixed parts of an elbow
  arrow as its fixed segments.
- **CNV-143** The canvas SHALL read a file that Excalidraw wrote, with its shapes, lines, texts, frames, groups,
  bindings and pictures.
- **CNV-144** IF a file holds something that a canvas does not know, THEN the canvas SHALL leave it out, or show a
  rectangle where others hold on to it, keep the rest, and name each kind of loss with its number.
- **CNV-145** WHERE a shape or an object that Excalidraw does not know was moved, turned or resized there, the canvas
  SHALL show it as that shape or object at its new place.
- **CNV-146** The canvas SHALL read the bindings of older arrows, so that they aim at the same point of the element.
- **CNV-147** IF a file is larger than the limits, or is no such file, THEN the canvas SHALL refuse it with an error
  that repeats nothing of it. No text SHALL make the canvas panic. A picture SHALL be taken only as bytes of a kind of
  picture that the canvas knows.
- **CNV-148** WHEN the canvas writes a library as a file (`excalidrawlib`) and reads it again, the library SHALL be
  the same.
- **CNV-149** The canvas SHALL read library files of both versions; a drawing of the first version has no name.
- **CNV-150** A library SHALL hold at most 1,000 drawings and 20,000 elements. WHEN a library is merged into another
  one, only drawings that are not in it SHALL be added, or none if they do not fit.
- **CNV-151** The library SHALL come with 18 drawings of its own, whose names the host can give.
- **CNV-152** The file SHALL hold the order of the slides, their notes and which are left out, each with its frame. IF
  the notes are longer than a canvas allows, THEN they SHALL be named as a loss.
- **CNV-153** The panel SHALL show each drawing with a picture and its name. WHEN the user presses a tile, the panel
  SHALL give the drawing to the host.
- **CNV-154** The arrow keys, Home and End SHALL go through the tiles in the lines in which they stand; Enter and the
  space bar SHALL take the current one.
- **CNV-155** WHILE the search holds letters, the panel SHALL show the drawings whose names contain every word of it,
  in upper or lower case, and say how many there are.
- **CNV-156** WHEN the user adds what is chosen on the canvas, the panel SHALL show it and put the focus in its name.
  WHILE drawings are edited, a press SHALL choose a drawing, whose name can be changed and which can be deleted. WHEN
  a drawing was deleted, the panel SHALL offer to bring it back to its place. IF nothing is chosen on the canvas, THEN
  the button to add SHALL be off and say why.
- **CNV-157** The panel SHALL ask the host to open and to save library files. After a file was read it SHALL say how
  many drawings are new, or why there are none. An empty library SHALL offer the drawings of CNV-151.
- **CNV-158** The panel SHALL show at most 100 drawings until the user asks for more.
- **CNV-159** The panel SHALL show in light and dark themes, with German texts and at a width of 360 points, with
  tiles of at least 44 by 44 points and no part outside of the panel.

## Arrange and find

- **CNV-160** WHEN the user aligns elements, the canvas SHALL move them to the left, middle or right, or to the upper,
  middle or lower line of the box around all of them, and measure a turned element by the box around what shows.
- **CNV-161** WHILE elements are aligned or distributed, the canvas SHALL move a group that is chosen as a whole as
  one, and a frame together with what it holds. WHERE only one group is chosen, it SHALL arrange the parts of that
  group.
- **CNV-162** WHILE elements are aligned or distributed, the canvas SHALL not count an arrow that holds on to an
  element, and SHALL move its ends with the elements.
- **CNV-163** WHEN the user distributes three or more elements, the canvas SHALL keep the outer two in place and make
  the room between all of them even. IF there is no room between them, it SHALL make the distances of their middles
  even.
- **CNV-164** WHEN the user mirrors elements, the canvas SHALL mirror places, angles, lines and pen lines in the box
  around them, exchange a shape for its counterpart where there is one, keep texts, pictures and objects readable, and
  let arrows hold on to the mirrored point.
- **CNV-165** WHEN the user groups elements, the canvas SHALL keep groups that are chosen as a whole within the new
  one, and SHALL not make a group of the same elements again. WHEN the user takes a group apart, it SHALL end the
  outermost group that is chosen as a whole.
- **CNV-166** WHERE the chosen elements are a part of a group, the canvas SHALL make the new group within that group.
  An element that is chosen without the rest of its group SHALL leave it, and a group with one member left SHALL end.
- **CNV-167** WHEN the user resizes several elements, the canvas SHALL scale their places and sizes from one box to
  the other, and letters by what both sides have in common. An element that is turned by anything but quarters SHALL
  keep its shape. No size SHALL become zero.
- **CNV-168** WHEN the user turns several elements, the canvas SHALL turn them around one point, and keep the parts of
  elbow lines level and upright.
- **CNV-169** IF nothing or only unknown elements are chosen, the canvas SHALL change nothing.
- **CNV-170** The canvas SHALL count an element to a frame if the middle of its box is in the frame and the box does
  not reach around it. WHEN a frame is new or resized, it SHALL take in elements without a frame and let go of those
  outside. Frames SHALL not stand in frames.
- **CNV-171** WHEN elements have been moved, the canvas SHALL count them to the top frame where they are now, keep
  them in their own frame while they are in it, and give a group one frame.
- **CNV-172** WHEN the user frames a choice, the canvas SHALL put a frame with 20 points of room around it, which
  holds the elements.
- **CNV-173** WHILE an element is moved or resized, the canvas SHALL snap the edges that move, and the middle of a
  moved element, to edges and middles of others within reach, and show one line along all elements that are on it.
- **CNV-174** WHILE an element is moved, the canvas SHALL snap it to the middle between two neighbours, or beside two
  at the distance that they have, and show the even distances.
- **CNV-175** WHEN the user searches, the canvas SHALL find the text in texts, labels, objects and names of frames,
  whatever the case of its letters, in the order of reading, with the line around each place, at most 1,000 places.
- **CNV-176** WHERE a grid is on, the canvas SHALL snap an edge that nothing else within reach holds to the nearest
  line of the grid.
- **CNV-177** The canvas SHALL not panic while snapping to boxes without a size, at the farthest places or with
  numbers that are not finite.
- **CNV-178** WHEN the user copies elements, the canvas SHALL give new names to elements and groups, bring what a
  frame holds, and let arrows hold on to the copies, or let go of what was not copied. The copy of a part of a group
  SHALL stay in that group.
- **CNV-179** WHEN a drawing is pasted, the canvas SHALL keep its own pictures where names clash, keep equal pictures
  once, count what lands in a frame to that frame, and change nothing if not all of it fits.

## Mind maps

- **CNV-260** The system SHALL place the topics of a mind map to the right, on both sides of the middle, or downwards,
  so that no two overlap and each stands beyond the topic before it, in the middle of those below it.
- **CNV-261** WHILE a map has two sides, the system SHALL keep them about even; when topics are added or removed, the
  others SHALL stay on their side.
- **CNV-262** The system SHALL give each branch next to the middle a color, which the topics below it share and which
  stays when branches are added, removed or moved. WHERE the user gives a topic a color, what follows from it SHALL
  take it.
- **CNV-263** WHEN a topic is moved, what follows from it SHALL move with it. The system SHALL refuse to move a topic
  below itself, and to move the one in the middle.
- **CNV-264** WHEN Alt and an arrow key are pressed, the system SHALL move the chosen topic in the direction that is
  seen on the screen: among its neighbors, below the one before it, or beside the one above it.
- **CNV-265** WHEN a topic is removed, the system SHALL choose the one beside it, or the one before it if there is
  none.
- **CNV-266** WHILE a topic is folded, the system SHALL hide what follows from it, show how many topics these are, and
  give their room to the others. A new topic below it SHALL open it.
- **CNV-267** The system SHALL read a map from indented text with tabs, spaces or signs of lists, and write it as text
  with one tab for each level. Copying and pasting in a map SHALL use this text.
- **CNV-268** IF a map would have more than 1,000 topics, 40 levels below the middle or 2,000 bytes in a topic, THEN
  the system SHALL refuse the change, keep the map, and say so.
- **CNV-269** WHEN an arrow key is pressed, the system SHALL choose the next topic in that direction.
- **CNV-270** WHEN a topic is dropped, it SHALL go below the nearest topic, or before or after it where the pointer is
  towards its upper or lower edge (left or right in a map that goes downwards). Farther than 60 points from all topics
  nothing SHALL change.
- **CNV-272** WHILE a map changes, the topic in its middle SHALL stay where it is on the canvas.
- **CNV-273** IF a new topic is left without a text, THEN the system SHALL take it away again. An unfinished text
  SHALL be kept when the user leaves the map.
- **CNV-274** WHILE the user is in a map, Tab SHALL add a topic below the chosen one, Enter one beside it, F2 or a
  letter SHALL write, Space fold, Delete remove, and Escape leave the map. WHILE a text is written, Enter SHALL end it
  and Shift+Enter begin a new line. Adding and writing a topic SHALL be one step to undo.
- **CNV-275** WHILE a topic is dragged, the system SHALL show it at the pointer and mark where it would go.
- **CNV-276** WHILE the user is in a map, a bar SHALL offer to add, fold, remove and color topics, and to choose the
  arrangement. Alt+F10 SHALL lead to it.
- **CNV-277** The bar SHALL keep its size at every scale and stay in the view, with targets of at least 44 points on
  touch.
- **CNV-278** The system SHALL tell assistive technology the topics as a tree, with their level, whether they are
  open, and which one is chosen.
- **CNV-279** WHEN a key or a button chooses or adds a topic, the drawing SHALL move so that this topic can be seen.

## Notes and cards

- **CNV-200** WHEN a text is turned into notes, each line SHALL become one note, and each cell that comes from a
  spreadsheet one, with its own line breaks; empty lines and cells SHALL become none.
- **CNV-201** The system SHALL make at most 1,000 notes of one text and SHALL cut each text at 20,000 bytes without
  breaking a letter.
- **CNV-202** WHEN many notes are put on the canvas, they SHALL stand in rows around the given point, with names of
  their own; IF one of them is refused, THEN the system SHALL add none.
- **CNV-203** The system SHALL refuse notes and cards with more than 20 tags, 4 kinds of reactions, 200 steps, 500
  bytes of a name, or 20,000 bytes of a text, of a title or of all steps together.
- **CNV-204** WHEN the user gives a reaction, its number SHALL go up by one, and WHEN they give it again, down by one;
  a reaction that nobody gave SHALL go away.
- **CNV-205** A tag SHALL have the same color wherever its name is typed. WHILE the user is in a note or a card, they
  SHALL be able to add tags and take them away; a name that is there already SHALL be added only once.
- **CNV-206** A card SHALL be filled in by keyboard alone: title, text, steps, tags, person, day and state. Enter
  SHALL begin a new step and Backspace SHALL remove an empty one.
- **CNV-207** WHEN the user leaves a note or a card, what was typed SHALL become part of it as one step to undo.
- **CNV-208** The letters of a note SHALL be the largest from 10 to 64 points with which the text and its longest word
  fit. IF the smallest do not fit, THEN the note SHALL grow downwards when it is changed. A card SHALL grow in the
  same way until all of it shows.
- **CNV-209** The day of a card SHALL be read in the order of the locale or as year-month-day. IF it cannot be read,
  THEN the card SHALL say how a day is written and SHALL keep the old one.
- **CNV-210** WHEN elements are sorted by color, tag or author, the system SHALL make a pile for each value in reading
  order, and one at the end for elements without a value.
- **CNV-211** WHERE the piles are laid out, they SHALL stand side by side from the place of the first element.
- **CNV-212** The system SHALL arrange elements as a row, a column, a grid or a pile, with an even distance that is
  limited to 1,000 points.
- **CNV-213** WHEN elements are arranged, a group and a frame with what it holds SHALL move as one, and locked
  elements SHALL stay.
- **CNV-214** Arrows that hold on to elements SHALL take no place in an arrangement and SHALL follow their elements.
- **CNV-215** The system SHALL sort a canvas of 20,000 elements without comparing each with each other.
- **CNV-216** WHEN an element becomes another kind, its text, its color, its identity, its groups, its angle and its
  middle SHALL stay; tags and the person SHALL stay between notes and cards.
- **CNV-217** IF the color of the old kind is not that of its area, THEN the new kind SHALL get that color as its
  area: yellow of a plain note, the ink of a text.
- **CNV-218** WHEN a card becomes another kind, its steps SHALL become lines of the text. WHEN only the paper of a
  note changes, everything else SHALL stay.
- **CNV-219** The system SHALL leave locked elements and kinds without a counterpart, such as lines, as they are, and
  SHALL name the elements that changed.

## Conversations

- **CNV-310** Each thing that a person does with the conversations SHALL be a value that the host sends to the others.
  Whoever has the same changes SHALL have the same conversations, in whatever order the changes came and however
  often, as long as no limit was reached. A change SHALL come from whom the host says, not from whom it names itself.
- **CNV-311** The system SHALL let a person change and remove only their own comments. Removing the first one SHALL
  remove the conversation. What was removed SHALL not come back with a change that comes late.
- **CNV-312** A conversation about an element SHALL go along when it is moved, changed in size or turned. WHEN the
  element is removed, the conversation SHALL stay where it was, say so, and go along again if the element comes back.
- **CNV-313** The system SHALL write conversations as text and read them again, for a file and for the network. All
  that somebody else knows SHALL be taken in as a whole, and only from whom the host trusts.
- **CNV-314** IF a change would exceed 2,000 conversations, 200 comments in one, 10,000 bytes of a comment, 200 bytes
  of a name, or has a place that is not finite or farther than 1 million points, THEN the system SHALL refuse it and
  keep the conversations.
- **CNV-315** The user SHALL begin a conversation with a tool (C) and a press, with the menu, or with C about what is
  chosen; with the tool, Enter SHALL put it in the middle of the view. The keyboard SHALL go to the field for the
  words. Comments SHALL be no change of the drawing and no step to undo.
- **CNV-316** A panel SHALL list the conversations, open, resolved or all, with answers, changes, removal and
  resolving, as in the comments of documents. The marks on the drawing SHALL be those of the list.
- **CNV-317** Each conversation SHALL have a mark with the letters and the color of who began it. Its size SHALL not
  depend on the scale, with a target of at least 44 points on touch. A press or Enter SHALL open the conversation, a
  drag or the arrow keys SHALL move it.
- **CNV-318** Marks that would cover each other SHALL stand as one with their number. A press SHALL enlarge the
  drawing until they stand apart.
- **CNV-319** The user SHALL be able to hide the marks (Shift+C). Someone who can only look at the drawing SHALL be
  able to comment, unless the host closes the conversations. Without a person that the host names as the user there
  SHALL be no comments.

## Planning poker

- **CNV-360** The system SHALL offer the decks Fibonacci, Fibonacci with ½ and round numbers, T-shirt sizes and powers
  of two, and own decks of 2 to 30 different cards with up to 32 bytes each. Each deck SHALL have a card for "I cannot
  tell" and one for a pause.
- **CNV-361** WHILE the cards are hidden, no change that the system gives to the host SHALL tell which card somebody
  chose, only that they did. WHEN the cards are shown, the system SHALL give the own card as an answer, and SHALL
  refuse another choice.
- **CNV-362** WHEN a change arrives twice or too late, it SHALL do nothing. WHEN two rounds begin at the same time,
  everyone SHALL go on with the same one.
- **CNV-363** WHEN the cards are shown, the system SHALL count each card with who chose it, and SHALL give the median,
  the nearest card to it (the larger of two), the smallest and the largest estimate, and whether all agree. For decks
  without numbers, the middle SHALL follow the order of the cards.
- **CNV-364** WHEN the group agrees on an estimate for a note or a card, the estimate SHALL become its tag in the
  place of the one before; for an entry of a list, it SHALL go into a field that can hold it, or into a new one. A
  locked element SHALL stay as it is.
- **CNV-365** The system SHALL remember up to 200 rounds of which cards were shown, with the estimate that was agreed
  on last.
- **CNV-366** WHEN somebody comes later, they SHALL be able to get all that is known, without hidden cards; who was
  away while the cards were shown SHALL still show their own.
- **CNV-367** The system SHALL refuse changes that nobody can have done and those beyond its limits (500 people,
  titles of 500 bytes, texts of 16 million bytes), and SHALL then change nothing. Each change SHALL be the same after
  its way as text.
- **CNV-368** A round SHALL be possible by keys alone, from the title to the agreed estimate. The estimate on the
  canvas SHALL be one step to undo.
- **CNV-369** The panel SHALL show who has chosen, name the lowest and the highest estimate, and say why own cards
  cannot be used. WHILE the panel is closed and somebody else began a round, the canvas SHALL ask the user once
  whether they join. On touch, each target SHALL be at least 44 points high and wide.

## Draw together

- **CNV-300** WHEN a step changes the drawing, the canvas SHALL give the change as one value: elements that are new,
  changed or gone, their order, the ground, the slides and the pictures. WHEN the change is applied to the drawing of
  another window, then only the parts of an element that the step changed SHALL change there.
- **CNV-301** The canvas SHALL write changes, spots and the state for someone who joins as text and read them again
  without loss. IF a text is broken, too long or from a later version, THEN the canvas SHALL refuse it with an error
  and stay as it is.
- **CNV-302** WHEN every window has received the same messages in the common order, every window SHALL have the same
  drawing, whatever was changed at the same time. WHERE two people changed the same part of an element, the later
  message SHALL count. The entries of a list with their fields, the cells of a table and the topics of a mind map SHALL
  each be a part of its own.
- **CNV-303** Elements that are added in two windows at the same time SHALL have different names. IF an arrow holds on
  to an element that someone else has deleted, THEN the canvas SHALL loosen that end.
- **CNV-304** WHILE the user draws, drags or writes, the canvas SHALL take changes of others without ending what the
  user does.
- **CNV-305** WHEN the user takes a step back, the canvas SHALL take back only a step of their own, and keep what
  others have changed since. IF a change of the user has no effect because others changed the same thing before, THEN
  the canvas SHALL say so until the user closes the notice or changes something. A step that moves something, such as a
  note that becomes an entry of a list, SHALL count or be left out as a whole, so that nothing is lost or there twice.
- **CNV-306** WHERE others are there, the canvas SHALL show the pointer of each with their name, a frame in their
  color around what they have chosen, a sign at what they change, and all of them in the toolbar. Assistive technology
  SHALL learn who is at an element. The canvas SHALL tell the host that the user is somewhere else only while others
  are there.
- **CNV-307** WHEN a pointer has not moved for 8 seconds, the canvas SHALL hide it until it moves. A pointer SHALL
  glide to its new place, but not where the user wants less motion. WHEN the user hides the others with the menu, the
  key U or the list of the people, their pointers, frames and signs SHALL go; the others SHALL still see the user.
- **CNV-308** WHEN the user follows someone, the canvas SHALL show the part that they see and go along, say whom it
  follows, and stop when the user moves the drawing, presses Escape or presses the button for it.
- **CNV-309** WHEN someone calls everyone, each other canvas SHALL follow them, but not while its user draws or
  writes; a call from before someone joined SHALL not count. All of this SHALL show in light and dark themes, with
  German texts and at a width of 360 points, with targets of at least 44 by 44 points for fingers.

## Voting, timer and hidden writing

- **CNV-340** The session SHALL come to the same state for everyone who took the same changes, in whatever order the
  changes of different people arrive. A change that comes twice or too late SHALL have no effect.
- **CNV-341** The session SHALL take a change only from the person who made it, and only within its limits: 1,000
  elements and 99 votes for each person in a voting, 500 people, 24 hours, 20,000 notes, 4,000,000 bytes of text. IF
  the number of a single change is more than 2^32 ahead of what is known, THEN it SHALL have no effect, so that nobody
  can shut out the later ones.
- **CNV-342** The system SHALL write a change as text and read it again. IF a text is broken, THEN the system SHALL
  refuse it and not repeat a part of it.
- **CNV-343** WHEN someone joins, the host SHALL get changes that bring them to the state of now. `catch_up` SHALL
  take them from a trusted source however far ahead they are, within the fixed limits.
- **CNV-344** The timer SHALL start with 1, 3, 5, 10 or 15 minutes, stop, pause, go on, and get one more minute, also
  after its end. The time that is left SHALL come from the time that the host gives.
- **CNV-345** WHILE the timer is on, everyone SHALL see the time that is left above the drawing, also with the panel
  closed.
- **CNV-346** WHEN the time is up, the system SHALL show it with a sign and words, and announce it once.
- **CNV-347** WHERE the host gives no time, the system SHALL offer neither the timer nor an end of votings by time.
- **CNV-348** WHEN someone starts a voting, it SHALL be about what they chose, or about all notes without a choice,
  with 1 to 99 votes for each person, with or without an end by time, open or secret.
- **CNV-349** WHILE a voting runs, each person SHALL be able to give several votes to one element and take them back,
  in the panel and at the element, there only WHILE it is shown large enough for the buttons, and SHALL not be able to
  give more than they have.
- **CNV-350** WHILE a voting runs, everyone SHALL see how many votes each person has given. WHERE it is open, they
  SHALL also see who voted for what and the sums; WHERE it is secret, only their own votes.
- **CNV-351** WHEN the one who started the voting ends it, or its time is up, the votes that they have SHALL count for
  all.
- **CNV-352** WHEN a voting is over, the panel SHALL list the elements by their votes, the same rank for the same
  number, and each element SHALL show its number until the user hides the result. WHERE it was secret, the names stay
  hidden.
- **CNV-353** Votings SHALL not change the drawing nor its steps to undo, and SHALL work where it can only be read.
- **CNV-354** WHILE notes are written hidden, each person SHALL see the text, tags, author and reactions only of notes
  that were there before and of their own. The notes of others SHALL show gray lines.
- **CNV-355** WHILE a note is hidden, neither assistive technology, the list of contents, the export, copying nor
  going into it SHALL give its text.
- **CNV-356** WHEN someone shows the notes, all SHALL be readable to everyone.
- **CNV-357** WHILE notes are written hidden, everyone SHALL see how many notes each person has written.
- **CNV-358** All acts SHALL work with the keyboard, and with a finger on targets of at least 44 by 44 points. What
  others start or end SHALL be announced.
- **CNV-359** Everything SHALL show in light and dark themes, in the theme projectious, with German texts and at a
  width of 360 points.

## Boards with cards that snap in, and templates for teams

- **CNV-370** WHILE the user drags things over a list, the list SHALL show itself with them: the gap at their place,
  the edge of the target column in its color, and the things as cards of the list at the pointer. WHEN the user lets
  go, the things SHALL become entries at that place, as one step to undo.
- **CNV-371** Several notes and cards SHALL land together, in their order from top to bottom. WHERE anything else is
  chosen with them, or the list is locked, nothing SHALL land. WHILE Ctrl, Command or Alt is held, things SHALL stay
  free. Escape SHALL take the whole drag back.
- **CNV-372** WHEN the user drags an entry out of its list, it SHALL go into another list at the place under the
  pointer, or become a card on the canvas where it is let go, as one step to undo. Until then nothing SHALL change.
- **CNV-373** Alt+Enter SHALL put the chosen things into the nearest list and lead the user to the new entry; in a
  list it SHALL put the chosen entry on the canvas as a card. A second Alt+Enter on that card SHALL lead on to another
  list, if there is one. Assistive technology SHALL hear where something landed and that it was taken out.
- **CNV-374** The head of a column SHALL show the number of its entries, also of those that a filter hides, its limit,
  and the sum of the estimates where there are any. IF there are more entries than the limit, THEN the column SHALL
  show it with a sign, a color and words, and still take entries.
- **CNV-375** A column MAY have a limit from 1 to 5,000 and a rule of at most 2,000 bytes. Two lines of the rule SHALL
  show below the head.
- **CNV-376** A press on the head of a column SHALL open its name, color, limit and rule. IF a limit is no whole
  number in its range, THEN the field SHALL stay open and say so.
- **CNV-377** The settings of a list SHALL lead to every column, and choose the field with the estimate or none.
- **CNV-378** A field MAY hold steps. The sheet of an entry SHALL tick, write, add and remove them; Enter SHALL go on
  with the next new step. A card SHALL show how many are done.
- **CNV-379** WHEN a thing or an entry changes between canvas and list, or between lists, its text, person, day,
  state, estimate, tags and steps SHALL go to the fields that can hold them, choices by their names. What has no field
  SHALL stay in the text, but for the author of a note.
- **CNV-380** The canvas SHALL offer 20 templates: Kanban, sprint board, sprint planning, daily, retrospective,
  start-stop-continue, four Ls, sailboat, user story map, estimation wall, risk board, Eisenhower matrix,
  brainstorming, flow chart, mind map, customer journey, SWOT analysis, week plan, decision matrix and organization
  chart.
- **CNV-381** Boards in templates SHALL be real lists and what lies beside them real notes and cards, not drawn boxes.
- **CNV-382** The Kanban template and the sprint board SHALL have limits and rules, and the Kanban template lanes.
- **CNV-385** The picture of a template SHALL show its real columns, lanes and cards.
- **CNV-386** A board of a template SHALL show all of its cards without scrolling, in English and in German. Lanes
  SHALL share the room of their board.
- **CNV-387** Files SHALL keep limits, rules, the estimate and steps. Files from before SHALL still open. IF a value
  is outside its range, THEN the list SHALL be refused.
- **CNV-388** All of this SHALL work in the neutral and the projectious theme, light and dark, at a width of 360
  points, and with targets of 44 points on touch at full size.
- **CNV-389** What is open over a list SHALL lie above all other elements, and the actions for an entry SHALL stay in
  view.

## Links

- **CNV-070** WHEN the user opens the address of an element, the host SHALL get it. The library SHALL follow no address.
- **CNV-071** The host SHALL get only addresses with `https`, `http` or `mailto` and without invisible characters, as a
  document allows them. IF an element of a file has another one, THEN it SHALL be left out and listed as `link`.

## Quality

- **Interaction capability (accessibility):** 0 acts need a drag (`CNV-061`).
- **Performance efficiency:** the work for a frame grows with what shows and not with the drawing (`CNV-022`).

## Security and data

*Denial of service:* `CNV-004`, before a drawing is stored, and `CNV-118`. *Spoofing:* an address in a drawing goes to the host, which decides
(`CNV-070`, `CNV-071`). *Information disclosure:* a picture that no element uses can be dropped before saving; the host does so when
what was removed must not go on.

**Data and class:** a drawing, possibly with texts about people; class set by the host. It is held in memory only.
**Secrets, authentication, cryptography:** none.
