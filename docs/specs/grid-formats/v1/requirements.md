# grid-formats: requirements (feature, v1)

Normative, *EARS* style. IDs `GRF-NNN` are unique in this slug and never reused. Names, limits and keys are in
`interfaces.toml`, which prevails for them.

## Formats

- **GRF-001** A scale SHALL color a value by its place between the smallest and the largest value of its column; with a
  middle it SHALL use one color on each side.
- **GRF-002** A bar SHALL start at zero, and a value below zero SHALL go the other way in another color.
- **GRF-003** Equal, single and very large values SHALL give a finite look; a missing value SHALL have none.
- **GRF-004** A sign SHALL be the first one whose filter passes, and SHALL carry its words for assistive technology.
- **GRF-010** Formats SHALL stand behind the value, never instead of it.

## Order

- **GRF-011** A title SHALL stand above each run of the columns of a group, also after the user moved or froze columns.
- **GRF-012** Pinned rows SHALL stay below the header while the others scroll, SHALL move sideways with the columns, and
  SHALL have a button that unpins them. This SHALL emit one `PinnedChanged`.
- **GRF-013** If a group names an unknown column or a column is in two groups, then the call SHALL return an error and
  change nothing. There SHALL be at most `pinned` pinned rows.

## Quality

- **Interaction capability (accessibility):** 0 meanings by color alone (`GRF-004`, `GRF-010`).
- **Performance efficiency (time behaviour):** values are measured once for each plan, not in each frame.

## Security and data

The host sets the rules and gives the values. *Denial of service:* pinned rows are limited (`GRF-013`), and values that
are huge or equal give a finite look (`GRF-003`). *Tampering* and *information disclosure* do not apply: formats change
no value and show nothing else than the values. *Spoofing*, *repudiation* and *elevation of privilege* do not apply: the
host acts on events in its own process. **Data and class:** cell values of the host, in memory only; class set by the
host. **Retention and deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.
