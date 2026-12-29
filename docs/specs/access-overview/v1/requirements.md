# access-overview: requirements (feature, v1)

Normative, *EARS* style. IDs `ACC-NNN` are unique in this slug and never reused. Names, signs and texts are in
`interfaces.toml`, which prevails for them. An access is **active** in the states `Active` and `Ending`.

## Both components

- **ACC-001** The components SHALL hold no state, change no host data, end no access themselves and read no clock.
- **ACC-002** Every text SHALL come from `Messages` or from the host.
- **ACC-003** A state SHALL be told by text and by the shape of its sign, never by color alone.
- **ACC-004** Every button SHALL work by pointer, `Enter` and `Space`, and one press SHALL report once.
- **ACC-005** Where the host gives no `on_end`, the buttons that end an access SHALL be disabled. Where it gives no
  `on_open`, the summary SHALL have no button.
- **ACC-006** Templates SHALL be filled in one pass: a host text that looks like a placeholder SHALL stay as it is.
- **ACC-007** No identity SHALL give an element the key of another one.

## The list

- **ACC-010** The list SHALL show every access of the host in the order of the host, each with its name, what it allows,
  its kind, its state and, where given, its detail. Long texts SHALL wrap.
- **ACC-011** The list SHALL announce the count of active accesses as a status. Without any access it SHALL show
  `access_none` in place of the list.
- **ACC-012** An access in the state `Active` SHALL offer to end it and report its identity. The entry SHALL stay as it
  is until the host passes another state or removes it.
- **ACC-013** In the state `Ending` the button SHALL stay in its place, disabled, and the access SHALL still count as
  active.
- **ACC-014** When the host sets an access from `Ending` back to `Active`, the list SHALL show the detail of the host and
  offer to end it again.
- **ACC-015** An access in the state `Remembered` or `Missing` SHALL have no button.
- **ACC-016** The name of each button that ends an access SHALL contain the name and the kind of the access.

## The summary

- **ACC-020** The summary SHALL be one line with the count and the names of the active accesses and no others.
- **ACC-021** Where the line is too narrow, the names SHALL be cut off on screen, the button SHALL stay inside, and the
  accessible name SHALL hold all names.
- **ACC-022** With `on_open` the summary SHALL have a button that reports that the user wants to see the list.

## Quality

- **Interaction capability (accessibility):** 100 % of the actions work without a pointer (`ACC-004`), and 4 of 4 states
  differ in text and in sign (`ACC-003`).
- **Reliability (faultlessness):** 0 accesses in the state `Ending` are shown as ended (`ACC-013`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** every value comes from the host; names may have been written by
other people and are drawn as plain text. *Spoofing:* a name cannot pose as a part of the library (`ACC-006`,
`ACC-007`). The components cannot know whether the list is complete or true: the host SHALL derive it from the accesses
it really holds. *Elevation of privilege:* the components grant and end nothing; ending is the work of the host, which
reports `Ending` until the access is really gone (`ACC-012`, `ACC-013`). *Information disclosure:* names of folders and
services can be confidential; the host chooses what it names, above all in a status bar that is always visible.
*Tampering* and *repudiation* do not apply: the components keep no state and no history. *Denial of service:* every
entry is built, so the host limits their number.

**Data and class:** names, rights and states, in memory only; class set by the host. **Retention and deletion:** nothing
is stored. **Secrets, authentication, cryptography:** none; a host never passes a key or token as text.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
