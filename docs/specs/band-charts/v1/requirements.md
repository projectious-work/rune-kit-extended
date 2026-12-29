# band-charts: requirements (feature, v1)

Normative, *EARS* style. IDs `BND-NNN` are unique in this slug and never reused.

## Bands

- **BND-001** A band SHALL fill the area between the lowest and the highest value of each sample with a line at both edges. The tooltip and the table SHALL say both values.
- **BND-002** A sample without a range SHALL leave a gap.
- **BND-003** A range that is not finite, or whose first value is above the second, SHALL be refused.
- **BND-004** A series SHALL be able to have the color of another one of the chart. An unknown one SHALL give `unknown_id`; bars, itself and a chain of such series `invalid_domain`.
- **BND-005** The deviation band SHALL lie a given number of standard deviations of each `count` samples around their mean, and begin where there are that many.

## Difference

- **BND-010** The area between two lines SHALL have one color where the first is above the second and another where it is below. It SHALL change exactly where the lines cross.
- **BND-011** Where one of the lines is missing there SHALL be no area. When one of them is hidden, the area SHALL be hidden.
- **BND-012** Both SHALL be lines of the chart with values at the same places; else the description is refused.

## Error bars

- **BND-020** A value with a range SHALL have a line from its lowest to its highest value with short ends. The tooltip and the table SHALL say the range with the value, and the axis SHALL reach around it.
- **BND-021** The error bar SHALL be told apart from the bar and from the ground in light and dark.

## Quality

- **Functional suitability (correctness):** means and deviations equal the values computed by hand with a difference below 1e-6 (`BND-005`).
- **Interaction capability (accessibility):** 100 % of the ranges can be read by keyboard and in the table (`BND-001`, `BND-020`).

## Security and data

- **BND-030** Any finite, infinite or missing values SHALL be drawn or refused with an error, never stop the program.

Data: values, names and texts come from the host, stay in its memory and keep the host's class. No files, network,
processes or clock. No secrets, authentication or cryptography.

| Threat (STRIDE) | Answer |
|---|---|
| Spoofing, repudiation | Does not apply: the charts know no users and keep no record |
| Tampering | The host's data are only read; every change is made by a function that the host calls or by the user in the host's window |
| Information disclosure | The table and the description say what the chart shows and nothing else |
| Denial of service | The limits on samples of `core-charts` hold; bands and differences are linear in the samples |
| Elevation of privilege | Does not apply: nothing is executed; names are drawn as text |
