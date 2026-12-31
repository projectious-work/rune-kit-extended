# distribution-charts: requirements (feature, v1)

Normative, *EARS* style. IDs `DIC-NNN` are unique in this slug and never reused.

## Distributions

- **DIC-001** The density of a group SHALL be estimated with a Gaussian kernel. The bandwidth SHALL follow
  Silverman's rule for each group, or be the one the host gives for all groups. A group whose values are all alike
  has no curve and shows its median alone. The same data SHALL give the same curve.
- **DIC-002** All curves of a chart SHALL share one scale of density, so that equal areas mean equal shares.
- **DIC-003** Violins, ridgelines and a swarm SHALL be pictures of the same state; a switch and the key V change
  them, and `ShapeChanged` reports it.
- **DIC-004** Every picture SHALL show the median; the violin also the middle half of the values. The readout and
  the table SHALL show count, median, quartiles and ends.
- **DIC-005** In a swarm every point SHALL stand at its true value; only the place across the axis is free. Points
  SHALL not cover each other where there is room; where there is none, they move closer together, and dots that no
  screen could part are drawn as one.
- **DIC-006** Values that are missing or not finite SHALL be left out and counted in the note. A group without
  values keeps its row.

## Marimekko

- **DIC-010** The width of a column SHALL be proportional to its sum and the height of a part to its share of the
  column, so that areas are proportional to values.
- **DIC-011** Only values above zero take room. Negative and missing values SHALL be listed in the table and counted
  in the note. A sum that is not finite SHALL give `overflow`.
- **DIC-012** The share of a column stands above it, the name and share of a part inside it, each only where it
  fits.

## Horizon

- **DIC-020** A row SHALL be cut into one to four bands of equal height from its base; another number gives
  `invalid_domain`. All rows share one height of a band.
- **DIC-021** Values above the base SHALL rise from the bottom, those below SHALL hang from the top in another
  color; each further band is darker. The legend SHALL give the values of each band.
- **DIC-022** A missing value SHALL leave a gap. A value between two gaps SHALL be a narrow bar.
- **DIC-023** The places SHALL rise; otherwise `out_of_order`, and `non_finite` for a place that is no number.

## Reading and input

- **DIC-050** Each chart SHALL have a readout at the pointer or current item, a table in the place of the picture
  (key T) with every group, part or value, and a text summary for assistive technology.
- **DIC-051** Every action SHALL be possible by keyboard as `interfaces.keys` says, and a new current item SHALL be
  announced.
- **DIC-052** A press or a tap SHALL make the item there the current one and keep its readout; Enter SHALL report
  `Activated` once. Escape SHALL clear the current item.
- **DIC-053** Series, sides of the base and marks SHALL be told apart by more than color.
- **DIC-054** Numbers in a picture may be shortened to fit; the readout and the table SHALL show them in full, and
  computed numbers rounded without a visible difference.
- **DIC-055** Each completed user action SHALL be one event; the component changes no host data. Pictures SHALL be
  computed when data, size, texts or choices change, not each frame.
- **DIC-056** The chart SHALL be usable at a width of 360 points. Labels that do not fit SHALL be left out or
  shortened, never drawn over each other; their full text stands in the readout and the table.

## Quality

- **DIC-060** **Performance efficiency (capacity):** 100,000 values of a distribution, 20,000 values of the other
  charts and 5,000 places are accepted; more are refused.
- **DIC-061** **Interaction capability (accessibility):** 100 % of the groups, parts and values stand in the table
  and can be reached by keyboard.

## Security and data

- **DIC-070** Input is the host's and may be hostile: too many items, repeated identities, numbers that are not
  finite and empty data SHALL give an error of `errors` or a chart that says so, never a panic. Titles SHALL be
  shown as text only. Nothing is read, written, sent or logged.
