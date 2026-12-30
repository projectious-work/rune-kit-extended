# feynman-diagrams: requirements (feature, v1)

Normative, *EARS* style. IDs `FEY-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Data

- **FEY-010** If an identity occurs twice, a line names a point that is not there, a number is not finite, a place
  is too far away, a particle that comes in or goes out has not exactly one line, or there is more than a limit allows, then the model SHALL refuse
  the diagram with a code.
- **FEY-011** The model SHALL tell the number of independent loops.

## Places

- **FEY-020** WHERE not every point has a place, the library SHALL arrange the diagram: what comes in at the left, what
  goes out at the right, each side in the order of the application, and all other points between them.
- **FEY-021** Processes with one exchanged particle, a box and two nested loops SHALL be arranged without a crossing. The
  same diagram SHALL always get the same places.
- **FEY-022** WHERE every point has a place, the library SHALL keep them.
- **FEY-023** Several lines between the same two points SHALL bend apart. A single directed one among an odd number, or
  beside one other line, SHALL stay straight.
- **FEY-024** A line from a point back to itself SHALL be a circle on the side with the most room.

## How a diagram is drawn

- **FEY-025** Every line SHALL begin and end at its two points, whatever its kind and its bend. Its kind SHALL be told
  by its form, never by color alone.
- **FEY-026** The arrow of a directed line SHALL point from its first to its last point.
- **FEY-027** A name SHALL take the first of its places where it covers no line and no other name, and else the one where
  it covers the least. Above 150 lines it takes the first.
- **FEY-028** A line SHALL end at the edge of a blob or of a crossed vertex.
- **FEY-029** WHERE a line has a momentum, an arrow of its own beside the line SHALL show its direction.

## Quality

- **FEY-030** **Interaction capability (accessibility):** 100 % of the points and lines SHALL be reached by keyboard. Each
  says its name, its kind and what it joins. The texts of the library SHALL be there in English and German.
- **FEY-031** **Interaction capability (mobile):** every sample of the gallery SHALL be shown as a whole on a screen that
  is 390 points wide.
- **FEY-032** WHERE the application asks for it and the feature `math` is on, names SHALL be read as formulas between
  dollar signs, and voices SHALL say them in words.
- **FEY-040** **Performance efficiency (capacity):** a diagram at both limits SHALL be arranged and drawn whole.

## Security and data

Names come from the application and are drawn as text. They are held in memory only. *Denial of service:* points and lines
have limits (`FEY-010`), and the work of the arrangement is bounded for each number of points (`FEY-040`). No secrets,
authentication or cryptography.
