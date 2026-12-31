# form-groups: requirements (feature, v1)

Normative, *EARS* style. The IDs are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Model

- **FGR-001** A group SHALL start with its least number of rows, or with the rows that the host sets. Its fields SHALL
  stand at the place of the group in the form.
- **FGR-002** Each row SHALL get a number that the form never gives again. The identity of a field in a row SHALL be
  `<group>/<number>/<field>`.
- **FGR-003** Rules, conditions and custom functions of a field in a row SHALL find a short identity first among the
  fields of its row, then among those of the form. A custom rule of the form SHALL be able to read all rows of a
  group.
- **FGR-004** The fields of a new row SHALL show no error until the user leaves them or submits, also after a failed
  submit. They SHALL count for the next submit.
- **FGR-005** WHEN a row is removed, its open checks SHALL be reported as cancelled.
- **FGR-006** `set_rows` SHALL set the rows that a reset returns to. `set_initial` SHALL refuse a field of a row.
- **FGR-007** While the condition of a group does not hold, the group SHALL have no values, no errors and take no
  rows; its rows SHALL be kept.
- **FGR-008** Rows of one group SHALL NOT change those of another.
- **FGR-009** A group SHALL have at most 500 rows, whatever the host asks for. Identities that occur twice, contain
  `/`, or name what is not there SHALL be refused, as `FRM-001` says.

## View

- **FGR-020** Each row SHALL have buttons that move it up and down. The focus SHALL stay on the button; at the first
  or last place it SHALL go to the button back.
- **FGR-021** After a removal the focus SHALL go to the next row, else to the one before, else to the button that
  adds. Adding SHALL focus the first field of the new row. Each of these actions SHALL be announced.
- **FGR-022** At the most rows the group SHALL say so and offer no more; at the least it SHALL offer no removal.
- **FGR-023** On submit, the focus SHALL go to the first invalid field, also in a row. Each row SHALL be a named group
  for assistive technology.
- **FGR-024** The fields of a row SHALL stand beside each other where each has a quarter of the reading width, and
  else below each other. At 390 points nothing SHALL stand outside the page.
- **FGR-025** Without a handler the group SHALL take no input. Its texts SHALL come from `InputMessages`.

## Quality

- **Performance efficiency (time behaviour):** a key in a form with 500 rows of three fields is applied in less than
  50 ms (`FGR-009`).
- **Interaction capability (accessibility):** 0 actions need a pointer (`FGR-020`, `FGR-021`).
- **Reliability (fault tolerance):** 0 answers to a removed row change the form (`FGR-005`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the user types values and adds rows; the host answers checks.
*Denial of service:* the number of rows is limited (`FGR-009`). *Tampering:* an answer for a removed row changes
nothing (`FGR-005`). *Information disclosure:* typed text stays out of debug output, as `FRM-040` says. *Spoofing*,
*repudiation* and *elevation of privilege* do not apply.

**Data and class:** typed values in memory only, class set by the host. **Retention and deletion:** the values of a
removed row are dropped at once. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
