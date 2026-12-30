# timing-diagrams: requirements (feature, v1)

Normative, *EARS* style. IDs `TMD-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Data

- **TMD-010** If an identity or a mark occurs twice, a link names a mark that is not there, a length is no number above 0, or a
  group has no end, then the model SHALL refuse the diagram with a code.
- **TMD-011** If there is more than one of the limits allows, then the model SHALL refuse the data with a code, and it SHALL do so
  before it takes the room for them.
- **TMD-012** The largest diagram that the limits allow SHALL be drawn as a whole.

## Signals

- **TMD-020** Each signal, value and link SHALL be a part with words that say its levels and times, in the unit of the
  application if it gave one. A signal with more than twelve levels SHALL say how many it leaves out. A clock SHALL be said as one
  thing.
- **TMD-021** The same time SHALL be at the same place in all signals. The view SHALL show a line for each step.
- **TMD-022** What a delay moves before the start SHALL be cut off.
- **TMD-023** A step SHALL be as wide as its values need, up to a limit. A value that still has no room SHALL be shortened, and its
  part SHALL keep all of its words.
- **TMD-024** Unknown levels SHALL be told apart by an area, levels that nobody drives by their height, and levels that are only
  pulled by a broken line, so that color is never the only sign.

## Measures and causes

- **TMD-030** A measure SHALL stand below the lower one of its two signals. Measures there SHALL not lie over each other.
- **TMD-031** A measure without words SHALL say the time between its edges.
- **TMD-032** A curved arrow from one signal to another SHALL end at the near side of the edge that it leads to, and SHALL take the
  one of its shapes that crosses the fewest values. Its words SHALL stand where they cover the least.

## WaveJSON

- **TMD-040** The model SHALL read signals, groups, spaces, periods, phases, gaps, marks and edges of WaveJSON, also with names
  without quotes, single quotes, comments and a comma after the last value.
- **TMD-041** If a text cannot be read, then the model SHALL refuse it with the line, the column and the kind of fault, and without
  any of its content. No text SHALL stop the application.
- **TMD-042** The model SHALL read registers of WaveJSON; a field without a name SHALL be reserved. A value SHALL be read exactly,
  or the text SHALL be refused.

## Bit fields

- **TMD-050** If a field has no bits, its value does not fit it, a register has an open field, or a group names a field that is not
  there, then the model SHALL refuse it with a code.
- **TMD-051** Bit 0 of a register SHALL stand at the right of the last row, that of a packet at the left of the first one.
- **TMD-052** Each name SHALL be shown: in its field, letter by letter if it has up to four and no room beside each other, and else
  below the row at a line that leads there. The name of a reserved field MAY be missing where it has no room.
- **TMD-053** Texts SHALL not lie over each other. A note that has no room SHALL stay in the words of its field.
- **TMD-054** An open field SHALL take the rest of its row or a whole one. Fields after it SHALL say how long they are and not where
  they stand. A field over more than three rows SHALL show as three with broken sides.
- **TMD-055** WHEN the application sets a value, the drawing SHALL show its bits, in each row of the field. IF the field has
  broken sides, or all fields with a value have more than 20,000 bits together, THEN only the words of the field SHALL say it.

## Gallery

- **TMD-060** The page `timing` SHALL show a bus in its four modes, a memory with measures, a text in WaveJSON, a register whose
  bits can be turned, and the head of a packet.

## Quality

- **Performance efficiency (capacity):** the largest diagram is arranged and drawn (`TMD-012`).
- **Interaction capability (accessibility):** each part is read out with its times or bits (`TMD-020`).

## Security and data

A text in WaveJSON may come from a stranger. It is read without any code being run. *Denial of service:* bytes, values, depth, pieces,
time and bits have limits (`TMD-011`, `TMD-041`). *Information disclosure:* a fault holds nothing of the text (`TMD-041`). No secrets,
authentication or cryptography.
