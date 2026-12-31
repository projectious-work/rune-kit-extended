# chart-builder: requirements (feature, v1)

Normative, *EARS* style. IDs `CBU-NNN` are unique in this slug and never reused.

## Table and recipe

- **CBU-001** The host SHALL give columns of numbers, times or names, all with the same number of rows. Repeated
  identities SHALL give `duplicate_id`, columns of different length `invalid_domain`, and more columns or values
  than `limits` `limit_exceeded`.
- **CBU-002** A recipe SHALL name the kind of chart, the column of each role and how several rows become one value.
  Building the same recipe with the same table SHALL give the same chart.
- **CBU-003** Only columns that fit a role SHALL be offered for it; values are numbers, and a time is a place along
  an axis. When the kind changes, columns that still fit SHALL stay, and open roles SHALL get the first fitting
  column.
- **CBU-004** Rows with the same place and series SHALL become one value: their sum, mean, smallest, largest or
  count. Rows whose place or value is missing or not finite SHALL be left out, and the builder SHALL say how many.
- **CBU-005** More than 60 places or 12 series SHALL give `TooMany`, and fewer than 3 axes of a radar chart
  `TooFew`, each with the number, instead of a picture that nobody can read. A slope chart needs exactly two ends.
  More than 1,830 days from the first to the last day of a calendar SHALL give `TooLong`. A value too large for a
  number SHALL give `Refused` and never a missing part.
- **CBU-006** Points MAY take a third column of numbers for their size, which makes them bubbles. A calendar SHALL
  take times only, each on its day in UTC. In a slope chart the five lines that change the most SHALL stand out.
- **CBU-007** The ends of a slope chart SHALL stand in the order of their numbers where both names are numbers, such
  as years, and else as the rows have them. The user SHALL be able to choose which name stands first.
- **CBU-008** Kinds that show parts of a whole, such as pies, shares, treemaps and a Pareto chart, SHALL offer only sum
  and count.
- **CBU-030** The kinds SHALL be those of the comparison of `spreadsheet-charts@v1`, in groups with a name each.
- **CBU-031** Bars at names SHALL grow the way that the user chooses: up, to the right or to the left. Lines SHALL have the
  look that the user chooses, as far as the kind allows it.
- **CBU-032** A combination SHALL take a second column of values. The user SHALL choose how each of the two is drawn and
  whether the second one has an axis of its own.
- **CBU-033** Prices SHALL need a time, the highest, the lowest and the closing price; the opening and the volume MAY be left
  out. When the kind is chosen, the columns SHALL be found by their titles in English and German. Rows of one time SHALL be
  one period.
- **CBU-034** A pie with a second picture SHALL show the smallest third of its parts there, at least two.
- **CBU-035** A map SHALL be offered only by a host that draws it. The host SHALL get the names of the table with their
  values, and `MapSpec::named_values` SHALL say which names are no region.

## Component

- **CBU-010** The builder SHALL show one choice for each role that the kind has, and the chart SHALL follow each
  choice at once. The chart shown is the component of its family, with its readout, table and keys.
- **CBU-011** Where the recipe gives no chart, the builder SHALL say in one sentence what is missing or too much,
  and announce it.
- **CBU-012** Each choice that changes the recipe SHALL report `Changed` once; choosing the same again reports
  nothing.
- **CBU-013** The choices SHALL stand beside the chart, or above it in as many columns as fit where the builder is
  narrower than 600 points.
- **CBU-014** Every choice SHALL be possible by keyboard and by touch, and each has a name that can be read aloud.

## Stored recipes

- **CBU-020** With the Cargo feature `serde` a recipe SHALL be stored with its version. A stored recipe of an
  unknown version or kind SHALL be refused; one that names a column that is gone SHALL load and give `Unfit`.

## Quality

- **CBU-060** **Performance efficiency (capacity):** 200 columns and 2,000,000 values are accepted; more are
  refused.
- **CBU-061** **Interaction capability (accessibility):** 100 % of the choices can be made by keyboard.

## Security and data

- **CBU-070** Input is the host's and may be hostile: too many items, repeated identities, numbers that are not
  finite and empty data SHALL give an error of `errors` or a chart that says so, never a panic. Titles SHALL be
  shown as text only. Nothing is read, written, sent or logged.
