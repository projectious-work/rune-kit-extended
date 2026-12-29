# json-tree: requirements (feature, v1)

Normative, *EARS* style. IDs `JST-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Reading

- **JST-001** The reader SHALL accept what *RFC 8259* calls JSON and nothing else. Each value SHALL keep its place, its name
  and its text as written; equal names SHALL all stay.
- **JST-002** Escaped pairs of halves SHALL be read as one sign; a half alone SHALL show as the replacement sign.
- **JST-003** IF a text is no JSON, THEN the reader SHALL give the line, the column and the kind of the first fault, and
  nothing of the text.
- **JST-004** IF a text exceeds one of the limits, THEN the reader SHALL refuse it with the name of the limit. It SHALL NOT
  call itself for each level.

## Rows

- **JST-010** The tree SHALL have a row for each value whose holders are all open. A row SHALL show the name or the place,
  and the value or how many it holds.
- **JST-011** The search SHALL compare names and values without regard to capital letters. WHEN the user goes to a match, the
  tree SHALL open what holds it. The number of matches SHALL show.
- **JST-012** WHEN the user asks for it, the value or its path SHALL go to the clipboard: a text without its quotes and
  escapes, everything else as written. That SHALL be announced.

## Look and use

- **JST-020** The tree SHALL be one stop of the Tab key. Up, Down, Home, End, PageUp and PageDown SHALL move, Right SHALL
  open or go in, Left SHALL close or go out.
- **JST-021** Each row SHALL be a tree item with its name, its level and whether it is open. The kind of a value SHALL be
  told by its form, not by color alone.
- **JST-022** A value that is too long for a row SHALL show in part, and SHALL be copied whole.
- **JST-023** Distances, colors and type SHALL come from the design layer, texts from `ViewerMessages`. Separate controls
  SHALL stand apart by `space.related`. A long name SHALL leave room for the value. Everything SHALL fit into 360 points, and
  WHERE the `Kit` has touch sizes, every control SHALL be at least 44 points high and wide.

## Size

- **JST-030** The tree SHALL build only the rows in view.

## Quality

- **Performance efficiency (capacity):** a list of 20,000 values builds fewer than 1,000 elements at a time (`JST-030`).
- **Interaction capability (accessibility):** 0 actions need a pointer (`JST-020`).

## Security and data

The text is untrusted input. *Denial of service:* `JST-004`, `JST-022` and `JST-030` bound the work. *Information
disclosure:* faults and debug output hold nothing of the text (`JST-003`). Nothing in the text is run, opened or fetched.

**Data and class:** what the text holds; class set by the host. It is held in memory only. **Secrets, authentication,
cryptography:** none.
