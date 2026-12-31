# calendar-heatmap: requirements (feature, v1)

Normative, *EARS* style. IDs `CAL-NNN` are unique in this slug and never reused.

## Days

- **CAL-001** The calendar SHALL show every day from the first to the last one, both included. The host SHALL give a value to any of them.
- **CAL-002** Each week SHALL be a column and each weekday a row, from the first day of the week, which is Monday unless the host sets another. The weeks SHALL go into as many rows as give the days the largest place, and all SHALL stay within the chart.
- **CAL-003** A day without a value SHALL be hollow with a dot, SHALL be said and listed as having no value, and SHALL be named in the legend.
- **CAL-004** A repeated day SHALL give `duplicate_id`, a value that is not finite `non_finite`, and a value outside the days or a last day before the first `invalid_domain`.
- **CAL-005** When the host replaces the days, the current day SHALL stay if the new ones have it.

## Reading

- **CAL-006** The color SHALL go from the lowest to the highest value, or to both sides of a middle, as in the heatmap. The legend SHALL name both ends.
- **CAL-007** Months SHALL be named above their first week and be apart by a line. If the days are of more than one year, the first month and each January SHALL name the year. A name without room SHALL be left out.
- **CAL-008** The readout SHALL say the weekday, the date and the value.

## Use

- **CAL-010** The calendar SHALL have one tab stop. Up and Down SHALL move by a day, Left and Right by a week, Page Up and Page Down by four weeks, Home and End to the ends; a step beyond the ends SHALL do nothing. Enter and a click SHALL report the day; Escape SHALL clear it; T and a button SHALL switch to the table.
- **CAL-011** It SHALL describe itself in text: the range, the number of values, the lowest and the highest with their days.
- **CAL-012** All texts SHALL come from the messages, all colors from tokens or the `Kit`. Light and dark SHALL both work.

## Quality

- **Functional suitability (correctness):** 100 % of the days are found by the pointer where they are drawn, in four sizes and four ranges (`CAL-002`).
- **Interaction capability (accessibility):** 100 % of the values can be read by keyboard and in the table (`CAL-010`).

## Security and data

- **CAL-020** More than 1830 days SHALL give `limit_exceeded`.

Data: values, names and texts come from the host, stay in its memory and keep the host's class. No files, network,
processes or clock. No secrets, authentication or cryptography.

| Threat (STRIDE) | Answer |
|---|---|
| Spoofing, repudiation | Does not apply: the charts know no users and keep no record |
| Tampering | The host's data are only read; every change is made by a function that the host calls or by the user in the host's window |
| Information disclosure | The table and the description say what the chart shows and nothing else |
| Denial of service | A limit on the days; every day is drawn once |
| Elevation of privilege | Does not apply: nothing is executed; names are drawn as text |
