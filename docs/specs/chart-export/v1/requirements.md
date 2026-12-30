# chart-export: requirements (feature, v1)

Normative, *EARS* style. IDs `CHE-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Data

- **CHE-001** The state of each chart named in `view_charts` SHALL give its data as a `Sheet`.
- **CHE-002** The sheet of a core chart SHALL have all samples of the shown series, one row for each x value in ascending
  order. A sample without a value and a series without a sample there SHALL leave the cell empty. Values SHALL be the
  numbers of the host, times those on the clock of the zone that the host names.

## Buttons

- **CHE-020** WHEN the user presses a button, the bar SHALL report its format and do nothing else. While the host says that
  a file is being made, the buttons SHALL be disabled and a word SHALL say so.
- **CHE-021** Each button SHALL have a name that says what it does, such as "Export as CSV", and SHALL work with the
  keyboard.

## Pictures

- **CHE-030** The picture SHALL have the size and sharpness of the request, whatever the size of the window. It SHALL show
  the viewport and the shown series of the chart, without buttons, pointer and selection. Nothing in the window SHALL
  change, and assistive technology SHALL not see the copy.
- **CHE-031** A request SHALL replace an open one and SHALL be reported once, as `Ready` or `Failed`, with its `RequestId`.
  A request that was given up SHALL not be reported.
- **CHE-032** If a side has no length or more than 10,000 points, the sharpness is above 8, or the picture has more than 50
  million pixels, then the request SHALL give `limit_exceeded` and change nothing.
- **CHE-033** The PNG file SHALL state its sharpness. Equal pictures SHALL give equal bytes.

## Every view

- **CHE-040** The library SHALL write a drawing as an SVG file and as pages of a PDF file: areas and lines with their own
  coordinates and letters as outlines. No file SHALL hold a font or a part of one, and none SHALL name a source outside
  itself. Equal drawings SHALL give equal bytes.
- **CHE-041** An SVG file SHALL have a title and SHALL name each of its words for assistive technology. Words of the host SHALL be written
  so that they cannot become markup.
- **CHE-042** If a drawing has more than 4 million points or 100 million pixels, or a side of no length or more than 10,000
  points, then the library SHALL give `limit_exceeded`.
- **CHE-043** The drawing of a component SHALL show what its picture in pixels shows, in the same places and colors. What
  has no outlines, such as a photo or a color gradient, SHALL be in it as pixels. Soft shadows SHALL be left out.
- **CHE-044** Where a host attaches the export to a view, the view SHALL have one button that opens a menu with the formats
  of the host: in its first toolbar, otherwise in a line above it. The menu SHALL work with the keyboard and by touch. The
  library SHALL report the finished file with its name, or why there is none, also when the view is gone before.
- **CHE-045** The picture SHALL show the view as it stands, in its size, look and language, without toolbars, choices,
  search fields and the buttons that turn pages. Hints in words and the mark of a chosen part stay. A list, table or day that scrolls by itself SHALL be in it with all of its rows and hours, up to the size of a picture.
  The room without content around it SHALL be cut off.
- **CHE-046** Each chart, map, network, tree, flow diagram, plan, calendar, booking table and board of the library SHALL
  give its data as a `Sheet`, and each of them in the gallery SHALL offer all formats.
- **CHE-047** WHEN the host turns the export off, the view SHALL be the same as without it.

## Quality

- **Reliability (fault tolerance):** 0 pictures of an older request are reported (`CHE-031`).
- **Interaction capability (accessibility):** 0 actions need a pointer (`CHE-021`).

## Security and data

The data and the picture are data of the host; they go to the host and nowhere else. The file names no user, time or path.
*Denial of service:* the size of a picture has a limit (`CHE-032`). The debug text of a picture holds its size only.
Texts from others stay texts: in CSV by `excel-export@v1`, in SVG and PDF by `CHE-041`. The number of points of a drawing has
a limit (`CHE-042`), and the sheet of a plan ends at 200,000 rows. No
secrets, authentication or cryptography.
