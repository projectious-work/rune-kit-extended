# chart-notes: requirements (feature, v1)

Normative, *EARS* style. IDs `NOT-NNN` are unique in this slug and never reused.

## Trends

- **NOT-001** A linear trend SHALL be the straight line with the least squares of the distances to the present values, with a value at each of their places.
- **NOT-002** A running mean of `n` SHALL be the mean of each sample and the `n - 1` before it. It SHALL begin at the `n`th and SHALL have a gap where one of them is missing.
- **NOT-003** A trend SHALL have the color of its series and a pattern of its own.
- **NOT-004** `LinearFit` SHALL give the slope, the middle and the part of the spread that the line explains.
- **NOT-005** A straight line through fewer than two different places, a mean of none or more than 1000 samples, and the trend of a band SHALL be refused with `invalid_domain`.

## Notes

- **NOT-010** If the host allows editing, then a tool SHALL begin a note on the current value, with the focus in the field. Enter or a button SHALL add it, and the host SHALL get the note. An empty text SHALL add nothing.
- **NOT-011** Escape SHALL leave the new note and give the focus back to the chart. Each note SHALL have a button that deletes it; the host SHALL get its identity. Both SHALL be announced.
- **NOT-012** Without editing, notes SHALL be shown and nothing SHALL be changeable.
- **NOT-013** A repeated identity SHALL give `duplicate_id`, a place that is not finite `non_finite`, and more than 200 notes or 500 characters in one `invalid_domain`.
- **NOT-014** Each note SHALL be a round sign with its number at its value, and a line in the list below with number, series, place and text. The tooltip and the announcement of the value SHALL say it too.
- **NOT-015** A note on a value that the chart does not have SHALL stay in the list and have no sign.
- **NOT-016** If data change while a note is written, then the note SHALL stay on its value. If the value is gone, the field SHALL close and nothing SHALL be added.

## Index chart

- **NOT-020** Each line SHALL show the change of its value since the start in percent, zero at the start. A line at the start SHALL carry the host's label.
- **NOT-021** A press on a value, or Enter on the current one, SHALL make its place the start, and the host SHALL get `StartChanged`.
- **NOT-022** The value at the start SHALL be the last present one at or before it, or else the first after it.
- **NOT-023** Anything but lines on a linear axis, and a line that is zero or negative at the start, SHALL be refused with `invalid_domain`; then nothing SHALL change. If the user chose the start, the reason SHALL be announced.
- **NOT-024** New values SHALL be shown whole. A window that the user chose SHALL stay as long as it has some of them.

## Quality

- **Functional suitability (correctness):** lines, means and changes equal the values computed by hand with a difference below 1e-6 (`NOT-001`, `NOT-002`, `NOT-020`).
- **Interaction capability (accessibility):** 100 % of the actions on notes can be done by keyboard (`NOT-010`, `NOT-011`).

## Security and data

- **NOT-030** The text of a note SHALL be drawn as text; it is never read as markup, link or code.

Data: values, names and texts come from the host, stay in its memory and keep the host's class. No files, network,
processes or clock. No secrets, authentication or cryptography.

| Threat (STRIDE) | Answer |
|---|---|
| Spoofing, repudiation | Does not apply: the charts know no users and keep no record |
| Tampering | The host's data are only read; every change is made by a function that the host calls or by the user in the host's window |
| Information disclosure | The table and the description say what the chart shows and nothing else |
| Denial of service | Limits on notes, characters and samples of a mean |
| Elevation of privilege | Does not apply: nothing is executed; names are drawn as text |
