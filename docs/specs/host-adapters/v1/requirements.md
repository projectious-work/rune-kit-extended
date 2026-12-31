# host-adapters: requirements (feature, v1)

Normative, *EARS* style. IDs `HAD-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them. `RKA-101` and `RKA-102` of the architecture apply.

## Both packages

- **HAD-011** The library and the gallery SHALL not depend on the packages.
- **HAD-012** A package SHALL use only the columns that the host names. It SHALL start no thread and keep no rows.

## SQLite

- **HAD-001** A cell SHALL be read as the kind that the host names for its column. A value stored in another way SHALL be
  shown as it is stored; raw bytes and numbers that are not finite SHALL give `unreadable_value`.
- **HAD-002** The filters, the condition joined by and and or, and the sort order SHALL give the rows and the order that
  `model.grid` gives for the same values, for cells that fit their column. Rows with equal values SHALL be ordered by their
  key.
- **HAD-003** The search SHALL find the rows in which one of the named columns contains the text, without regard to case and
  without wildcards.
- **HAD-004** Every value SHALL be a bound parameter. Names SHALL come only from the host and SHALL be quoted. A column that
  the host did not name SHALL give `unknown_column`.
- **HAD-005** If the table or a column does not exist, or a column is named twice, then opening SHALL fail.
- **HAD-006** If a request exceeds a limit of `limits`, then the package SHALL give `limit_exceeded`. After an error no
  transaction SHALL stay open.
- **HAD-007** Changes SHALL be written together or not at all, and only if every cell still has the value that the user saw;
  otherwise the package SHALL give `conflict`.
- **HAD-008** The rows and their number SHALL come from one state of the file.
- **HAD-009** The host SHALL be able to stop a request from another thread, which then gives `interrupted`.
- **HAD-010** Errors and debug texts SHALL name no value, statement, table or file.

## HTTP

- **HAD-020** The rows of the answer SHALL be read by the kinds that the host names, decimal numbers without rounding.
- **HAD-021** The request SHALL hold the whole question in the form of `http_format`.
- **HAD-022** If the answer has another form, more rows than asked for, a value that does not fit its column, or more bytes
  than the limit, then the package SHALL give an error and no rows.
- **HAD-023** Credentials SHALL be added by the client of the host. No error or debug text SHALL hold the address, a
  credential or text of the service.
- **HAD-024** A request SHALL end after the time that the client of the host names, or after 30 seconds.
- **HAD-025** Changes SHALL be sent in one request. The status 409 SHALL give `conflict`.
- **HAD-026** A question that cannot be put into the format SHALL not be sent.

## Quality

- **Functional suitability (correctness):** 0 differences to the grid over 8 kinds of columns and more than 200 filters each
  (`HAD-002`).
- **Security (integrity):** 0 texts of a user reach a statement (`HAD-004`).

## Security and data

Rows are data of the host, possibly personal; they are kept in memory for the time of a call. *Injection:* bound parameters
and quoted names of the host (`HAD-004`); JSON is written by `serde_json`. *Information disclosure:* `HAD-010`, `HAD-023`.
The host decides about HTTPS and should ask for it with `https_only`. *Denial of service:* limits of rows, bytes and values,
the time limit (`HAD-024`) and stopping (`HAD-009`). *Tampering:* changes check the value before (`HAD-007`). *Elevation of
privilege:* the host opens the file, read-only where nothing is edited, and the service checks what a user may see and do.
