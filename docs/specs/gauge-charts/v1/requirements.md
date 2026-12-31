# gauge-charts: requirements (feature, v1)

Normative, *EARS* style. IDs `GAC-NNN` are unique in this slug and never reused.

## Gauge and values against targets

- **GAC-001** A goal SHALL have a scale from its first to its last value, an optional value, an optional target and
  optional bands that rise and end with the scale. A scale without width, a target outside it or bands that do not
  end with it SHALL give `invalid_domain`; bands that do not rise SHALL give `out_of_order`.
- **GAC-002** The length of a gauge's arc and of a bar SHALL be proportional to how far the value lies along the
  scale. A value beyond the scale SHALL be drawn at its end, and the readout and the table SHALL show the true
  value.
- **GAC-003** A missing or non-finite value SHALL be drawn as no bar or arc and written as missing; the note below
  the chart SHALL count the missing ones. It is never drawn as zero.
- **GAC-004** The band of a value SHALL be named in words beside the gauge and in the readout. A value at the border
  of two bands is in the upper one.
- **GAC-005** A target SHALL be a line across the bar or arc, and its value SHALL stand in the legend, the readout
  or the table.
- **GAC-006** A goal SHALL be met when its value is at the target or above it; where the host gives a limit instead,
  when the value is at the limit or below it. Without a value or target nothing SHALL be said about it.

## Funnel

- **GAC-010** The width of a stage SHALL be proportional to its value, and the largest stage takes the full width.
- **GAC-011** Each stage SHALL show its value and its share of the first stage with a value above zero. The readout
  and the table SHALL also show the share of the stage before.
- **GAC-012** A share whose base is missing or not above zero SHALL be left open instead of being drawn or computed.
  A stage that is larger than the one before SHALL be shown as it is.

## Radar

- **GAC-020** A radar SHALL have at least three axes; fewer SHALL give `invalid_domain`. The axes stand clockwise
  from the top.
- **GAC-021** Without a scale of its own an axis SHALL run from zero, or the smallest value where that is lower, to
  the largest value. Tick numbers stand on the first axis only where all axes have the same scale.
- **GAC-022** A missing value SHALL interrupt the outline; the outline is filled only where it is whole.
- **GAC-023** A press on a name in the legend SHALL hide or show its series and report `SeriesToggled`; a hidden
  series is skipped by the keyboard.

## Reading and input

- **GAC-050** Each chart SHALL have a readout at the pointer or current item, a table in the place of the picture
  (key T) with every goal, stage or value, and a text summary for assistive technology.
- **GAC-051** Every action SHALL be possible by keyboard as `interfaces.keys` says, and a new current item SHALL be
  announced.
- **GAC-052** A press or a tap SHALL make the item there the current one and keep its readout; Enter SHALL report
  `Activated` once. Escape SHALL clear the current item.
- **GAC-053** Series SHALL be told apart by more than color.
- **GAC-054** Numbers in a picture may be shortened to fit; the readout and the table SHALL show them in full, and
  computed numbers rounded without a visible difference.
- **GAC-055** Each completed user action SHALL be one event; the component changes no host data. Pictures SHALL be
  computed when data, size, texts or choices change, not each frame.
- **GAC-056** The chart SHALL be usable at a width of 360 points. Labels that do not fit SHALL be left out or
  shortened, never drawn over each other; their full text stands in the readout and the table.

## Quality

- **GAC-060** **Performance efficiency (capacity):** 100 goals or stages and 100 axes with 100 series are accepted;
  more are refused.
- **GAC-061** **Interaction capability (accessibility):** 100 % of the values stand in the table and can be reached
  by keyboard.

## Security and data

- **GAC-070** Input is the host's and may be hostile: too many items, repeated identities, numbers that are not
  finite and empty data SHALL give an error of `errors` or a chart that says so, never a panic. Titles SHALL be
  shown as text only. Nothing is read, written, sent or logged.
