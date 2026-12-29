# file-manager: requirements (feature, v1)

Normative, *EARS* style. IDs `FLM-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Entries

- **FLM-001** Folders SHALL come before files. Names SHALL be ordered without regard to capital letters, and numbers in them
  as numbers. The user SHALL be able to order by name, size and time in both directions.
- **FLM-002** The user SHALL be able to choose one, several, a range or all entries. The choice SHALL stay with the entries
  when they are renamed or ordered anew.
- **FLM-003** WHILE the list has the focus, typed letters, small or capital, SHALL lead to the next entry that starts with them.
- **FLM-004** Entries SHALL show as rows or as tiles. Tiles SHALL show the picture that the host gives.

## Names

- **FLM-010** A name SHALL be refused if it is empty, is `.` or `..`, holds `/`, `\\`, a control sign or a sign that turns
  the direction of text or ends a line, is longer than 255 bytes, or is the name of another entry without regard to capital letters. The
  reason SHALL show at the field.
- **FLM-011** More than 200,000 entries and an identity that occurs twice SHALL be refused.

## Changes

- **FLM-020** Opening, creating, renaming, moving and deleting SHALL be reported to the host with a `RequestId`. An answer to
  any other request SHALL change nothing and give `Stale`.
- **FLM-021** WHILE a change is open, no other SHALL start. IF the host refuses, THEN its reason SHALL show and the entries
  SHALL stay.
- **FLM-022** A folder SHALL NOT move into itself or into what it holds.
- **FLM-023** WHEN the user deletes, the file manager SHALL ask first, with the name of a single entry or the number of
  several. Cancel and Escape SHALL report nothing.
- **FLM-024** Entries SHALL move by drag onto a folder or a part of the path. Everything that a drag does SHALL also work
  with buttons. What was deleted SHALL no longer wait to move.
- **FLM-025** Entries that are read only SHALL NOT be renamed, moved or deleted. The host SHALL check each request itself.

## Look and use

- **FLM-030** The list SHALL build only the entries in view.
- **FLM-031** Distances, colors and type SHALL come from the design layer, texts from `FileManagerMessages`. Below 600 points
  of width, size and time SHALL stand below the name. Everything SHALL fit into 360 points, and WHERE the `Kit` has touch sizes,
  every control SHALL be at least 44 points high and wide.
- **FLM-040** The list SHALL be one stop of the Tab key with the arrow keys, Home, End, PageUp and PageDown, Space to choose,
  Shift for a range, Enter to open, F2 to rename, Delete to delete, Backspace to go up, and Ctrl or Cmd with A, X and V to
  choose all, to take and to move here. After each question the focus SHALL return to the list.
- **FLM-041** The folder SHALL show loading, empty and failed, the latter with the reason and a way to try again.

## Quality

- **Performance efficiency (capacity):** a folder with 50,000 entries builds fewer than 2,000 elements at a time (`FLM-030`).
- **Interaction capability (accessibility):** 0 actions need a drag (`FLM-024`, `FLM-040`).
- **Reliability (fault tolerance):** 0 late answers change what shows (`FLM-020`).

## Security and data

Names are untrusted input. *Tampering:* a name cannot leave its folder (`FLM-010`), but the host resolves identities, never
names, and checks each path. *Spoofing:* signs that turn the direction of text are refused in new names. *Elevation of
privilege:* the file manager hides what is not allowed but grants nothing (`FLM-025`). *Denial of service:* `FLM-011` and
`FLM-030`.

**Data and class:** names, sizes and times, possibly personal; class set by the host. They are held in memory only, and debug
output holds no names. **Secrets, authentication, cryptography:** none.
