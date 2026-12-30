# geometry-figures: requirements (feature, v1)

Normative, *EARS* style. IDs `GMF-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Figures

- **GMF-010** A point SHALL be given by its place or constructed from points before it: a share of a line, a turn, a
  foot, the crossing of two lines, of a line and a circle, or of two circles.
- **GMF-011** The model SHALL give the distance of two points and the smaller angle at a point.
- **GMF-012** If a construction has no result, a point is unknown or there twice, a number is not finite, or data exceed
  the limits, then the model SHALL refuse the figure with a code.
- **GMF-013** Two different units for the axes SHALL be refused where they would distort a circle, an arc, an angle or a
  length.
- **GMF-014** The numbers of an axis SHALL be multiples of 1, 2 or 5 times a power of ten, at least 40 points apart,
  and written with the digits that they need. The axes cross at zero, or at the end that is nearest to it.
- **GMF-015** WHERE a figure has axes, a curve SHALL end at their ranges. It SHALL have a gap at each value that is not
  finite, and the curve of a function also where the function jumps.

## How a figure is drawn

- **GMF-016** The name of a point SHALL stand in the widest gap between the lines that leave it.
- **GMF-017** The size of an angle SHALL stand between its sides without touching them, where there is room.
- **GMF-020** A text SHALL take the first of its places in which it covers no other text and no line, and else the one
  in which it covers the least.
- **GMF-021** Each point with a name, and each line, area, angle, length and curve that has something to say, SHALL be a
  part that can be selected. Its name uses the signs of geometry, such as ∠BAC, |AB| and ⊙M; its details give the size.
- **GMF-022** A right angle SHALL be drawn as a square, every other one as an arc. Arcs that would cover each other
  SHALL have different radii.
- **GMF-023** A figure within the limits SHALL be drawn whole.

## Sets

- **GMF-030** One to four sets SHALL be shown so that each combination has a region of its own.
- **GMF-031** The area of the regions of a set SHALL add up to that of its outline.
- **GMF-032** WHERE the application asks for it, two sets SHALL have areas in proportion to their values, the shared one
  included.
- **GMF-033** Such a set SHALL lie inside the other one if all of it is shared, and beside it if nothing is.
- **GMF-034** If a set or a region is there twice, a set is unknown, a value is not finite, or values cannot be shown in
  proportion, for example because a region would be too small to be seen, then the model SHALL refuse the diagram with a code.
- **GMF-035** The name of a set SHALL stand at its outline outside of all sets, or in it if it lies inside another one.
- **GMF-036** The model SHALL tell whether a text fits into a region.
- **GMF-040** A text that does not fit SHALL stand beside the diagram with a line to its region. No text SHALL cover
  another one in a diagram of up to three sets.
- **GMF-041** Each region SHALL be a part that can be selected. Its name uses the signs of sets, such as A ∩ B \ C.
- **GMF-042** WHERE the sets are taken from something larger, a frame with its name SHALL surround them and all texts.
- **GMF-043** Sets with the same outline SHALL share one name, such as A = B.
- **GMF-044** The application SHALL be able to emphasize any regions, such as a union or a difference; the sets then
  become paler.

## Quality

- **GMF-050** **Performance efficiency (capacity):** 500 points, 500 marks and 50,000 values of curves are accepted;
  more are refused.
- **GMF-051** **Interaction capability (accessibility):** 100 % of the parts are reached by keyboard, through the view of
  the drawings.

## Security and data

Names and texts are data of the application; they are held in memory only and drawn as plain text. *Denial of service:*
points, marks, values, sets and entries have limits (`GMF-012`, `GMF-034`, `GMF-050`), and the search for places looks
at a bounded number of lines. No secrets, authentication or cryptography.
