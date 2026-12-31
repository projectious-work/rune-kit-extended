# range-charts: requirements (feature, v1)

Normative, *EARS* style. IDs `RGC-NNN` are unique in this slug and never reused.

## Ranges with two points

- **RGC-001** Each row SHALL show its first value as a hollow point, its second as a filled point and a line between
  them, on one scale for all rows. A line over the whole scale carries each row.
- **RGC-002** Both values of a row SHALL be written beside it with their unit, the second one stronger.
- **RGC-003** The scale SHALL begin at zero where no value is below it and end at a round number, unless the host sets
  its ends. A value beyond such ends stands at the end and is counted in the note.
- **RGC-004** The host SHALL name both points; the names stand in the legend. Empty names make no legend.
- **RGC-005** Where one value of a row is missing, the other SHALL be shown alone, and the missing one SHALL be named
  as missing. Two equal values SHALL both be visible.
- **RGC-006** `of_values` SHALL compute both values from raw values as shares of 0 to 1, between neighbors in a
  straight line. Missing and infinite values are left out; a share outside 0 to 1 gives `invalid_domain`.
- **RGC-007** Without its scale a chart SHALL be usable as a single row in a list, a card or an explanation. Charts
  of the same width whose hosts set the same ends SHALL have their points at the same places.

## Events

- **RGC-010** Each event SHALL be a short upright line at its time or number, in the row of its group. All rows share
  one scale from the first to the last event.
- **RGC-011** Events SHALL be read in the order of their time, whatever order the host gives. Values that are not
  finite are counted in the note.

## Reading and input

- **RGC-020** Each chart SHALL have a readout at the pointer or current item, a table in the place of the picture
  (key T) with every row or event, and a text summary for assistive technology.
- **RGC-021** Every action SHALL be possible by keyboard as `interfaces.keys` says, and a new current item SHALL be
  announced. Enter SHALL report `Activated` once.
- **RGC-022** The chart SHALL be usable at a width of 360 points: where the names and values have no room beside the
  scale, they stand above the line of their row. Labels that do not fit SHALL be left out or shortened, never drawn
  over each other.
- **RGC-023** The two points SHALL be told apart by more than color.

## Quality

- **RGC-030** **Performance efficiency (capacity):** 100 rows, 100,000 raw values and 20,000 events are accepted; more
  are refused.
- **RGC-031** **Interaction capability (accessibility):** 100 % of the rows and events stand in the table and can be
  reached by keyboard.

## Security and data

- **RGC-040** Input is the host's and may be hostile: too many items, repeated identities, numbers that are not
  finite and empty data SHALL give an error of `errors` or a chart that says so, never a panic. Titles SHALL be
  shown as text only. Nothing is read, written, sent or logged.
