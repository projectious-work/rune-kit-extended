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

## Quality

- **Reliability (fault tolerance):** 0 pictures of an older request are reported (`CHE-031`).
- **Interaction capability (accessibility):** 0 actions need a pointer (`CHE-021`).

## Security and data

The data and the picture are data of the host; they go to the host and nowhere else. The file names no user, time or path.
*Denial of service:* the size of a picture has a limit (`CHE-032`). The debug text of a picture holds its size only. No
secrets, authentication or cryptography.
