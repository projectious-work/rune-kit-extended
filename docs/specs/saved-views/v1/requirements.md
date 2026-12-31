# saved-views: requirements (feature, v1)

Normative, *EARS* style. IDs `SVV-NNN` are unique in this slug and never reused. Names, limits and keys are in
`interfaces.toml`, which prevails for them.

## Model

- **SVV-001** `ViewList` SHALL refuse two views with one identity, and SHALL neither change nor remove a view that is
  `fixed`.
- **SVV-002** A name SHALL be refused if it is empty, longer than `name` or taken by another view, in whatever case.

## Controls

- **SVV-010** Choosing a view SHALL arrange the grid and emit `Chosen`. If the arrangement differs from the chosen view,
  then this SHALL show as a sign and in words, and the user SHALL be able to update the view or to discard the change.
- **SVV-011** The user SHALL be able to save the arrangement as a new view, and to rename and delete one that is not
  `fixed`. Deleting SHALL be confirmed first and SHALL NOT change the table. Each step SHALL emit one event, and the
  host changes its list.
- **SVV-012** A view that names columns that the grid does not have SHALL be shown without them, and the user SHALL be
  told. A view that the grid cannot show, such as one of a newer version, SHALL change nothing and emit nothing, and the
  user SHALL be told. What the grid limits or its provider cannot do SHALL NOT count as a difference.
- **SVV-013** Escape SHALL leave naming and deleting without a change, and all controls SHALL work by keyboard.

## Quality

- **Interaction capability (user error protection):** 0 views are deleted by a single press (`SVV-011`).

## Security and data

A stored view may come from anyone, such as another user. *Tampering:* the grid checks each arrangement as any other and
leaves out unknown columns (`SVV-012`). *Denial of service:* names and conditions are limited; the host limits the
number of views and the size of the text it reads. *Information disclosure:* a view can hold values in its filters; the
host decides who sees it. *Spoofing*, *repudiation* and *elevation of privilege* do not apply: the host acts on events
in its own process. **Data and class:** cell values of the host, in memory only; class set by the host. **Retention and
deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.
