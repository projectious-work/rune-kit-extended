# value-dragging: requirements (feature, v1)

Normative, *EARS* style. IDs `DRV-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## For all views

- **DRV-001** Without `on_move` a view SHALL look and act as before, and no value SHALL move.
- **DRV-002** WHEN the user lets a value go at another value, the view SHALL hand the application one move with what the value belongs to,
  the value as it was and the value as the user wants it. WHILE the value is under way, the application SHALL hear nothing.
- **DRV-003** After a move the view SHALL show what the application has put into its state. So an application refuses a move by
  doing nothing.
- **DRV-004** IF a drag is broken off, or ends at the value where it began, THEN nothing SHALL be handed over and the view SHALL show the
  data again.
- **DRV-005** IF the application gives other data while a value is under way, THEN the drag SHALL end without a move.
- **DRV-006** WHILE a value is under way, the view SHALL say the new value in a box beside it, in the format of the view.
- **DRV-007** WHERE the mouse would take a value, the cursor SHALL be an open hand, and a closed one WHILE it holds it. Anywhere else a drag
  SHALL do what it did before.
- **DRV-008** The description of a view whose values move SHALL say how.

## Steps

- **DRV-010** A drag SHALL change a value in steps of 1, 2 or 5 times a power of ten, no smaller than a point of the plot is worth and no
  finer than the decimals of the data, of which at most `decimals` count.
- **DRV-011** A value that was moved SHALL have no more digits than its step.
- **DRV-012** WHEN the user presses Alt and an arrow key, the current value SHALL go to the next step in that direction. Such a step is about
  four points of the plot. Where a value goes one way only, right and up SHALL make it larger, and left and down smaller.
- **DRV-013** The end of a share SHALL follow the pointer: the value SHALL become the one that makes this share while the others stay. The last
  share ends where the whole ends, so its height SHALL follow the pointer. One value that is the whole SHALL NOT move.
- **DRV-014** A time SHALL go in steps that read well on a clock or a calendar, no finer than what the data count in.

## Core charts

- **DRV-020** Bars, lines, areas, points and bubbles SHALL follow the pointer in every arrangement: upright, lying, to the left, side by side,
  stacked, in shares, and on a second axis.
- **DRV-021** Points and bubbles over an axis of numbers SHALL go both ways. All others SHALL keep their place and change their value only.
- **DRV-022** On a logarithmic axis a value SHALL stay above zero. In a stack a value SHALL keep its sign.
- **DRV-023** Values that the library computed, bands, and the values of a live chart SHALL NOT move.
- **DRV-024** WHERE values of one line stand closer together than `apart`, the mouse SHALL take only the current one.
- **DRV-025** WHILE a value is under way, the chart SHALL be drawn with it, and its axes SHALL stay. An error bar SHALL go along.

## A finger

- **DRV-030** WHEN a finger taps a value, that value SHALL become the current one and get a handle of at least `handle`. Only the handle
  SHALL move it; every other drag of a finger SHALL scroll the page or move the view, as before.
- **DRV-031** A tap on the handle SHALL go to the value under it, as if the handle were not there.
- **DRV-032** The current value SHALL have an arrow for each direction in which it can go, so that color does not say it alone.

## Special charts

- **DRV-040** The values of gauges, goals, funnels, radars, polar charts, dumbbells and events SHALL move along their scale, and the points of
  an XY chart up and down. On a scale that the application set they SHALL stop at its ends. On one that follows the data they SHALL
  go to at most `beyond` of it.
- **DRV-041** On a gauge the value SHALL follow the pointer around the middle, and SHALL NOT jump from one end to the other.
- **DRV-042** The view SHALL show a line or a ring where the value would be, and SHALL draw the chart anew only with the data of the application.
- **DRV-043** An item with two values, such as a goal with its target, SHALL let both move. With Shift, the keys of `DRV-012` SHALL move the
  second one. The move SHALL say which of the two it is.
- **DRV-044** Functions and rules of an XY chart SHALL NOT move, because they have no values of their own.

## Maps

- **DRV-050** A place of a map SHALL follow the pointer in both directions. Its steps SHALL be at least a hundredth of a degree fine where the
  data are as fine or coarser.
- **DRV-051** A place SHALL stay on the map: between 180 degrees west and east, and as far north and south as the map goes.
- **DRV-052** The view SHALL say the new place in degrees north and east.

## Quality

- **Interaction capability (accessibility):** 100 % of the values that a pointer moves can be moved by keyboard (`DRV-012`, `DRV-043`).
- **Functional suitability (correctness):** the value that is handed over is drawn at most one step from where the pointer let it go (`DRV-010`, `DRV-020`).

## Security and data

- **DRV-060** A view SHALL hand over only finite numbers.

Data: values, names and texts come from the application, stay in its memory and keep its class. No files, network,
processes or clock. No secrets, authentication or cryptography.

| Threat (STRIDE) | Answer |
|---|---|
| Spoofing, repudiation | Does not apply: the views know no users and keep no record |
| Tampering | A view only proposes; the application changes its data and can refuse |
| Information disclosure | A move holds the value and the name of what it belongs to, and nothing else |
| Denial of service | A move of the pointer looks at no more than 2,000 values of a line of a core chart, and once at each value that a special chart draws, of which there are at most 20,000 |
| Elevation of privilege | Does not apply: nothing is executed |
