# point-charts: requirements (feature, v1)

Normative, *EARS* style. IDs `PTC-NNN` are unique in this slug and never reused.

## Bubbles

- **PTC-001** The area of a bubble SHALL be in proportion to its value; the largest of the chart SHALL have one fixed size. The tooltip and the table SHALL say the value under the title that the host gives.
- **PTC-002** A size below zero SHALL be refused with `invalid_domain`, one that is not finite with `non_finite`. A sample without `y` SHALL have no bubble.

## Donut

- **PTC-010** A donut SHALL draw the parts above zero clockwise from the top in the host's order, each as long as its share, and SHALL show the sum in the middle.
- **PTC-011** If more than six parts are above zero, then the smallest SHALL be one gray piece at the end; of exactly six the smallest SHALL be gray under its own name. The table SHALL list every part, also those of zero.
- **PTC-012** A repeated identity SHALL give `duplicate_id`, a value that is not finite `non_finite`, a value below zero or a sum that is not finite `invalid_domain`.
- **PTC-013** Without a value above zero the ring SHALL be gray and the description SHALL say so.
- **PTC-014** The list with sign, name, value and share SHALL stand beside the ring, or below it in a narrow area. Without room for either the ring SHALL stand alone and a readout SHALL name the current part.
- **PTC-015** A press on a piece and on its line in the list SHALL choose the same part. The current part SHALL stand out in the ring, in the list and in the middle.
- **PTC-016** Where the pointer is a finger, each line of the list SHALL be at least 44 points high.
- **PTC-017** A part SHALL keep its color when the host replaces the parts, as long as it is drawn in color.

## Connected points

- **PTC-020** A connected chart SHALL draw a line from the lowest to the highest shown point of each category, below the points. It SHALL be allowed only for categories with nothing but points; else `invalid_domain`.

## Slope chart

- **PTC-030** A slope chart SHALL draw one line for each thing from its first to its second value on one common scale, under the names of the two times.
- **PTC-031** A key or the pointer on a line SHALL say its name, both values and the difference with its sign.
- **PTC-032** Up to five marked lines SHALL have the colors, patterns and shapes of the series; all others SHALL be gray.
- **PTC-033** Names and values SHALL stand at both ends. A name that is too long SHALL be shortened.
- **PTC-034** Labels SHALL NOT cover each other: they move apart, and where not all have room, the current and the marked ones come first.
- **PTC-035** The keys SHALL go through the lines from the highest to the lowest second value.

## Both components

- **PTC-040** Each SHALL have one tab stop, the arrow keys, Home and End, Enter to choose, Escape to clear, and T and a button for the table. Escape without a current item SHALL reach what is around.
- **PTC-041** Each SHALL describe itself in text and announce the current item. All texts SHALL come from `ChartMessages`, all colors from tokens or the `Kit`.
- **PTC-042** At 390 points of width everything SHALL stay within the chart.

## Quality

- **Functional suitability (correctness):** the areas of two bubbles have the ratio of their values with an error below 1 % (`PTC-001`).
- **Interaction capability (accessibility):** 100 % of the values can be read by keyboard and in the table (`PTC-011`, `PTC-031`, `PTC-040`).
- **Flexibility (adaptability):** ring and list stay within every area from 20 to 1400 points in width (`PTC-014`, `PTC-042`).

## Security and data

- **PTC-050** More than 1000 parts or 200 lines SHALL give `limit_exceeded`.

Data: values, names and texts come from the host, stay in its memory and keep the host's class. No files, network,
processes or clock. No secrets, authentication or cryptography.

| Threat (STRIDE) | Answer |
|---|---|
| Spoofing, repudiation | Does not apply: the charts know no users and keep no record |
| Tampering | The host's data are only read; every change is made by a function that the host calls or by the user in the host's window |
| Information disclosure | The table and the description say what the chart shows and nothing else |
| Denial of service | Limits on parts and lines; six pieces are drawn at most |
| Elevation of privilege | Does not apply: nothing is executed; names are drawn as text |
