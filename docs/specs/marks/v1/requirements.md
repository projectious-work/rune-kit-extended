# marks: requirements (feature, v1)

Normative, *EARS* style. IDs `MRK-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which prevails for
them.

## What can be marked

- **MRK-001** The layer SHALL let the user mark every element of its content that has a key or a text, without any help of the
  content.
- **MRK-002** The user SHALL be able to mark words in every text that the content shows, also in a text with several styles and over
  several texts.
- **MRK-003** WHERE the view tells its parts, a mark SHALL remember the part, with its words or an area of it where they are meant.
- **MRK-004** IF there is nothing to mark at a place, THEN the layer SHALL say so and make no mark.
- **MRK-005** WHERE a page of a document has words with places, the user SHALL choose its words. WHERE it has none, such as a scan,
  all tools SHALL mark the place that the user draws.
- **MRK-006** WHERE a text is laid out anew at each width, such as a document, a mark SHALL be on its words and not on a place. IF
  there are none, THEN the layer SHALL make no mark.

## Tools

- **MRK-010** WHEN the user presses a place with the tool for points, the layer SHALL make a mark with a number there, and the field
  for its comment SHALL get the keyboard.
- **MRK-011** WHEN the user draws around something with the tool for circles, the mark SHALL be on everything of which most is
  inside: lines of texts by their words, and other things as a whole. IF nothing is, THEN the mark SHALL be on that area of the
  smallest thing around it.
- **MRK-012** WHEN the user draws over words with the tool to underline or to highlight, the mark SHALL be on whole words.
- **MRK-013** WHEN the user draws a frame, the mark SHALL be on that area of the smallest thing around it, and the user SHALL be
  able to give it a label.
- **MRK-014** The user SHALL be able to choose one of six colors, to hide the marks, and to move and delete a mark.
- **MRK-015** WHILE a tool is used, a press SHALL NOT reach the content.

## Keys and voice

- **MRK-020** The user SHALL be able to do everything with the keys: take a tool, go to each part and to its words, take more words,
  mark, leave, open and delete a mark.
- **MRK-021** WHEN the keys choose a part, its text SHALL be read out and the part SHALL come into view.
- **MRK-022** Each mark that shows SHALL be a button with its number, its kind and what it is on.
- **MRK-023** On touch, each mark and each tool SHALL have the size of a control for a finger.

## Staying in place

- **MRK-030** A mark SHALL show on the thing that it is on, wherever that is after scrolling, sorting, a new size or other content.
  Words SHALL be found again in a changed text by themselves and by what stands around them.
- **MRK-031** IF the thing or its words are gone, THEN the mark SHALL NOT show on the view, and its conversation SHALL say so.
- **MRK-032** IF the thing does not show now, such as a row further down, THEN the mark SHALL count as away and not as lost.
- **MRK-033** WHEN the user opens a mark in the list, the thing SHALL come into view where the view can do that.
- **MRK-034** A mark in a table SHALL stay at its row and column, in a pivot at its members and its measure, in a document at its
  words, and on an image or a page at its share of it, after sorting, filtering, folding, editing and zooming. IF the marked words
  of a cell change, THEN `MRK-031` counts.
- **MRK-035** A mark at a value of a chart SHALL stay at its value on the axes, also beside others at the same x, and one on a node,
  a shape or a place of a map at that thing, after zooming, panning, laying out again and moving the thing.
- **MRK-036** WHERE names stand beside their thing, such as on a map, a mark on the name SHALL be on the thing.

## Application

- **MRK-040** The layer SHALL ask the application for every change. It SHALL show the change after `done`, and the reason after
  `failed`.
- **MRK-041** WHILE no user is named, or without a handler, the marks and comments SHALL only be read.
- **MRK-042** `write_marks` and `read_marks` SHALL keep everything of the marks. A file of a later version SHALL give
  `unsupported_version`, and what is no mark SHALL give `invalid_domain`.
- **MRK-043** A mark without a number SHALL get the next free one, and a number SHALL NOT change later.
- **MRK-044** The application SHALL be able to take in changes that somebody else made.
- **MRK-045** IF the marks of a book together would take more than a file may have, THEN the change SHALL be refused, so that whatever
  a book holds can be read again after it was written.
- **MRK-046** Debug output of marks SHALL hold no words and names, and no keys and identities of what is marked.

## Quality

- **Interaction capability (operability):** the tools work with the mouse, a finger and the keys.
- **Interaction capability (accessibility):** a mark is told apart by its number and form, never by its color alone.
- **Performance efficiency (time behaviour):** without marks and without a tool, the layer reads nothing of its content.
- **Performance efficiency (capacity):** the limits are in `interfaces.toml`.

## Security and data

Marks may come from others. The reader takes no file beyond its limits and runs nothing from it. Texts of marks are shown as plain text,
shortened where laying them out would take long. Debug output follows `MRK-046`. The application checks
who may change what. No secrets, authentication or cryptography.
