# tally-and-lens: requirements (feature, v1)

Normative, *EARS* style. IDs `TAL-NNN` are unique in this slug and never reused.

## Ring of counted things

- **TAL-001** A tally SHALL be a ring from the top and clockwise, on which each counted thing has the same length and
  the groups follow each other in the order of the host.
- **TAL-002** Each thing SHALL be a segment of its own as long as segments are wide enough to be told apart; beyond
  that a group is one band.
- **TAL-003** The name, the count and the share of each group SHALL stand beside its part of the ring. No name covers
  another or the ring; one that has to move away is joined to its group by a line.
- **TAL-004** WHERE names have no room around the ring, they SHALL stand in two lines, or else in a list below it. In a
  chart too small for a list, the ring alone is drawn, and readout and table have the names.
- **TAL-005** The number of all things, and what they are, SHALL stand in the middle of the ring.
- **TAL-006** The host MAY say what a group means: best, good, neutral, bad, worst or open. The color follows, and the
  name beside it says the same without color.
- **TAL-007** A group without anything SHALL keep its name in the chart, and the keyboard and the pointer reach it.

## A part shown larger

- **TAL-010** WHERE the host names a part of the plane of an XY chart, the chart SHALL show that part a second time
  with axes of its own, beside the chart or, where that is narrow, below it.
- **TAL-011** A frame SHALL mark the part in the chart, and two lines SHALL join it with the larger picture, except
  one that would lie on the axis. These lines cross no text.
- **TAL-012** The larger picture SHALL be computed from the data and not be a scaled image: functions are asked anew,
  and lines, signs and texts keep their size.
- **TAL-013** Moving and zooming SHALL change the first picture only. The frame moves with it and is left out while
  the part is out of view.
- **TAL-014** Pointer and readout SHALL work in both pictures.
- **TAL-015** WHERE there is no room for both pictures, the chart alone SHALL be drawn, with the frame.

## Magnifier

- **TAL-020** A user SHALL turn a magnifier on and off with a button and the key L. It shows four times as large what
  is at the pointer or, while the keyboard is used, at the current item.
- **TAL-021** The magnifier SHALL follow a drag, and the plane stays while it is on. With touch controls it stands
  above the finger.
- **TAL-022** The readout SHALL stand beside the magnifier, not on it, where there is room.
- **TAL-023** Turning it on or off SHALL report `MagnifierToggled`; the host can read and set it.

## Color along a line

- **TAL-030** The color of one series of an XY chart MAY stand for a value: its height, a value of each point, or a
  value of each place. Between two points the color goes evenly from one to the other.
- **TAL-031** The whole scale of colors SHALL be seen on the ground with a contrast of at least 3 to 1, where the
  colors of the tokens allow it.
- **TAL-032** A value that is not the height SHALL stand in the readout, the table and the exported sheet with its name
  and unit, and the legend SHALL give both ends of the scale.
- **TAL-033** Beside a missing value the line SHALL have the color of its series, not a color of the scale.

## Quality

- **TAL-040** **Interaction capability (accessibility):** each chart SHALL have the readout, table, text summary and
  keys of `scientific-charts@v1`, and SHALL be usable at a width of 360 points.
- **TAL-041** **Performance efficiency (capacity):** 100 groups of up to 4,294,967,295 things are accepted; more groups
  are refused.

## Security and data

- **TAL-050** Input may be hostile: odd counts, parts, values and texts SHALL give an error of `errors` or a chart,
  never a panic. Titles SHALL be shown as text only. Nothing is read, written, sent or logged.
