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
