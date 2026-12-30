# xy-charts: requirements (feature, v1)

Normative, *EARS* style. IDs `XYC-NNN` are unique in this slug and never reused.

## Points and curves

- **XYC-001** A series SHALL be pairs of numbers in any order. A line joins them in the order of the host, so it may
  go back and cross itself. A pair without a value interrupts the line.
- **XYC-002** A series of points SHALL be shown as signs, a line, both, steps or stems, as the host says.
- **XYC-003** `cumulative` SHALL show for each value which share of all values does not exceed it, from 0 to 1.
- **XYC-004** A course SHALL be a curve whose both numbers come from one parameter.

## Functions

- **XYC-010** A function SHALL be computed for the part of the plane that is shown, again after each zoom or move, and
  more closely where it bends. The number of its evaluations is bounded, however wild it is.
- **XYC-011** A line SHALL be interrupted where the function has no value, at a pole and at a jump. No line SHALL join
  both sides of a pole.
- **XYC-012** Without ends from the host, the height SHALL be chosen so that a pole does not flatten the rest.
- **XYC-013** The area between a function and zero SHALL be filled where the host says so.
- **XYC-014** At the pointer the chart SHALL give the exact place and the value of each function there.

## Formulas

- **XYC-020** A text of numbers, variables, the constants, functions and signs of `interfaces.formula` SHALL become a
  function. A power binds more than a sign before it, and powers are read from the right. Between a number or closing
  bracket and what follows it, `*` may be left out, but not between two numbers.
- **XYC-021** Any other text SHALL give an error that says where it is wrong. A formula can only compute; it cannot
  name, read or call anything of the host.
- **XYC-022** Formulas SHALL be limited in length and depth as `limits_formula` says, and computing one SHALL take
  a time that grows only with its length.

## Axes

- **XYC-030** Each axis SHALL be linear or logarithmic. A logarithmic axis shows only values above zero; others are
  counted in the note.
- **XYC-031** Both axes MAY cross at zero, stay at the edge while zero is out of view, count in parts of π, and have
  units of equal length.
- **XYC-032** Around the data there SHALL be 5 % of air, except below what grows out of zero.

## Moving and zooming

- **XYC-040** A user SHALL move the plane by dragging and zoom by wheel, pinch, buttons and keys; one button and the
  key 0 show all data again. Zooming keeps the place below the pointer.
- **XYC-041** Each completed move or zoom SHALL report `ViewChanged` once. The host can read and set the view; new
  data that take the same room keep it.
- **XYC-042** An item chosen by keyboard outside the view SHALL be brought into view.

## Vector fields

- **XYC-050** A field SHALL have one vector for each crossing of rising places. It is shown as arrows, whose length is
  the strength, or as streamlines, which are wider where it is stronger; a switch and the key V change the picture.
- **XYC-051** The legend SHALL give the strength of the longest arrow or widest line. A missing vector leaves a hole.
- **XYC-052** Streamlines SHALL follow the vectors, keep a distance from each other and end after one full turn.

## Reading and input

- **XYC-060** Each chart SHALL have a readout at the pointer or current item, a table in the place of the picture
  (key T) with every point, or a function at round places, and a text summary for assistive technology.
- **XYC-061** Every action SHALL be possible by keyboard as `interfaces.keys` says, and a new current item SHALL be
  announced.
- **XYC-062** Series SHALL be told apart by more than color.
- **XYC-063** The chart SHALL be usable at a width of 360 points; labels that do not fit are left out, never drawn
  over each other.

## Quality

- **XYC-070** **Performance efficiency (capacity):** 20,000 points and 10,000 vectors are accepted; more are refused.
- **XYC-071** **Interaction capability (accessibility):** 100 % of the points and vectors stand in the table and can
  be reached by keyboard.

## Security and data

- **XYC-080** Input is the host's or the user's and may be hostile: too many items, numbers that are not finite,
  functions without any value and any text as a formula SHALL give an error of `errors` or a chart that says so, never a
  panic. Titles SHALL be shown as text only. Nothing is read, written, sent or logged.
