# excel-export: requirements (feature, v1)

Normative, *EARS* style. IDs `XLS-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## The host

- **XLS-001** The library SHALL give the bytes of the file. The host SHALL ask for its place and write it.
- **XLS-002** Making a workbook SHALL be a plain function over data that can run in a thread of the host.

## Values

- **XLS-010** A number SHALL be a number of Excel if 15 digits hold it exactly. Any other whole or decimal number SHALL be
  text with all its digits, at the right of the cell. A decimal number SHALL show its own number of places.
- **XLS-011** A date from 1900-03-01 to 9999-12-31 SHALL be a date of Excel, an earlier or later one SHALL be text. An
  instant SHALL be the time on the clock of the zone that the host names.
- **XLS-012** Text SHALL be written as text, so that no program takes it for a formula. Signs that XML does not know SHALL
  be written in the way of Excel, such as `_x0001_`.
- **XLS-013** The name of a sheet SHALL be changed where Excel does not take it: forbidden signs, more than 31 characters,
  an empty name or one that is there already.
- **XLS-014** If the sheets exceed a limit of `limits`, then the function SHALL give `limit_exceeded` and write nothing.
- **XLS-015** Equal sheets SHALL give equal bytes. The file SHALL hold no time, user name or path.

## Tables

- **XLS-020** A grid SHALL give a sheet with the rows, the order and the columns that the host names, with the titles in the
  first row. That row SHALL stay in view when the sheet scrolls.
- **XLS-021** The same sheet SHALL give delimited text by the rules of `data-grid@v2`, its protection against formulas
  included.

## Quality

- **Functional suitability (correctness):** 0 values of the test workbook differ after they were read by another program
  (`XLS-010` to `XLS-012`).
- **Compatibility (interoperability):** 2 independent readers open the file without a repair (`XLS-020`).

## Security and data

The values are data of the host, possibly personal; they go into the bytes for the host and nowhere else. *Injection:* text
cannot become a formula (`XLS-012`) or XML. *Information disclosure:* the file names no user, computer or path (`XLS-015`);
an error holds no value. *Denial of service:* limits (`XLS-014`). No secrets, authentication or cryptography.
