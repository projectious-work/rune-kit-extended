# detail-rows: requirements (feature, v1)

Normative, *EARS* style. IDs `DTR-NNN` are unique in this slug and never reused. Names, limits and keys are in
`interfaces.toml`, which prevails for them.

## Behaviour

- **DTR-001** If the host supplies details, then each row without rows below it SHALL have a sign that opens and closes
  them, and several rows SHALL be able to be open.
- **DTR-002** Alt with Down and Up SHALL open and close the details of the row of the cursor, and Enter SHALL do so
  where the cell has no editor. The cursor SHALL pass details.
- **DTR-003** A press on details SHALL select their row, and controls inside SHALL work as anywhere.
- **DTR-004** Open details SHALL be kept by identity, SHALL stay with their row through sorting and filtering, and SHALL
  be dropped with a row that is gone. Each step of the user SHALL emit one `DetailsChanged` with all open rows.
- **DTR-005** Details SHALL work for a provider and in the leaves of a tree.
- **DTR-006** Details SHALL be as wide as the visible part of the table and stay there while the columns scroll
  sideways. On touch the sign SHALL be at least as large as `touch` of the design layer.
- **DTR-007** Details SHALL carry a name that says whose they are.

## Quality

- **Performance efficiency (resource use):** details outside the visible area are not built.

## Security and data

The host draws the details from its own data. *Denial of service:* only what is in view is built. *Tampering* and
*information disclosure* do not apply: the grid passes an identity to the host and nothing else. *Spoofing*,
*repudiation* and *elevation of privilege* do not apply: the host acts on events in its own process. **Data and class:**
cell values of the host, in memory only; class set by the host. **Retention and deletion:** nothing is stored.
**Secrets, authentication, cryptography:** none.
