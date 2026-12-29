# polar-charts: requirements (feature, v1)

Normative, *EARS* style. IDs `PLC-NNN` are unique in this slug and never reused.

## Polar

- **PLC-001** Angles SHALL be degrees. Zero stands at the top and angles rise clockwise, or zero stands at the right
  and angles rise against the clock, as the host chooses. Angles beyond a full turn go on around the circle.
- **PLC-002** The distance from the middle SHALL be proportional to how far the value lies along the scale: from
  zero, or the smallest value where that is lower, to the largest, or the scale of the host. A value beyond it is
  drawn at the end, and the readout shows the true value.
- **PLC-003** A series SHALL be a line, points or sectors. Sectors of several series stand side by side, and sectors
  of different angles SHALL NOT cover each other. A missing value interrupts a line; a value between two gaps is a
  sign. An angle that is no number SHALL give `non_finite`.

## Ternary

- **PLC-010** A mixture SHALL stand where its three shares put it; the shares are the amounts divided by their sum,
  so any unit will do.
- **PLC-011** A mixture with a negative or non-finite amount or without any amount SHALL not be drawn; it is listed
  in the table and counted in the note.
- **PLC-012** Each side SHALL carry the shares of one part, with the name of the part at its corner.

## Smith

- **PLC-020** An impedance SHALL be given in ohms and drawn by its reflection against the reference: (z - 1) / (z +
  1) with z the impedance divided by the reference. A reference that is not above zero SHALL give `invalid_domain`.
- **PLC-021** An impedance with a negative resistance or a number that is not finite SHALL not be drawn; it is
  listed in the table and counted in the note.
- **PLC-022** The readout and the table SHALL show frequency, resistance, reactance, reflection and standing wave
  ratio; for a full reflection the ratio is left open.

## Reading and input

- **PLC-050** Each chart SHALL have a readout at the pointer or current item, a table in the place of the picture
  (key T) with every value or mixture, and a text summary for assistive technology.
- **PLC-051** Every action SHALL be possible by keyboard as `interfaces.keys` says, and a new current item SHALL be
  announced.
- **PLC-052** A press or a tap SHALL make the item there the current one and keep its readout; Enter SHALL report
  `Activated` once. Escape SHALL clear the current item.
- **PLC-053** Series and groups SHALL be told apart by more than color.
- **PLC-054** Numbers in a picture may be shortened to fit; the readout and the table SHALL show them in full, and
  computed numbers rounded without a visible difference.
- **PLC-055** Each completed user action SHALL be one event; the component changes no host data. Pictures SHALL be
  computed when data, size, texts or choices change, not each frame.
- **PLC-056** The chart SHALL be usable at a width of 360 points. Labels that do not fit SHALL be left out or
  shortened, never drawn over each other; their full text stands in the readout and the table.

## Quality

- **PLC-060** **Performance efficiency (capacity):** 20,000 values in 100 series are accepted; more are refused.
- **PLC-061** **Interaction capability (accessibility):** 100 % of the values stand in the table and can be reached
  by keyboard.

## Security and data

- **PLC-070** Input is the host's and may be hostile: too many items, repeated identities, numbers that are not
  finite and empty data SHALL give an error of `errors` or a chart that says so, never a panic. Titles SHALL be
  shown as text only. Nothing is read, written, sent or logged.
