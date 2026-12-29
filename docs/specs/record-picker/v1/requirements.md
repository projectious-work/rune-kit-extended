# record-picker: requirements (feature, v1)

Normative, *EARS* style. The IDs are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Model

- **RPK-001** The search SHALL find the records that hold every word of the search in any of their values, case
  ignored, in the order of the host.
- **RPK-002** Records with a value that is the whole search SHALL come first.
- **RPK-003** WHERE the host has searched itself, the list SHALL show all its records and the total that the host
  names.
- **RPK-004** A list with an identity twice, with a record that has more or fewer values than columns, with no column
  or more than 12, or with more than 100,000 records SHALL be refused.
- **RPK-005** The search SHALL run only when the text or the list changes.

## View

- **RPK-020** The field SHALL open with Enter, Space, arrow down or a press, with the focus in the search. Arrows,
  PageUp and PageDown SHALL move, Enter SHALL choose, Escape SHALL close without a choice. A disabled record SHALL NOT
  be chosen. After closing, the focus SHALL be on the field.
- **RPK-021** If the field is not required, a button SHALL take the choice back. Choosing the chosen record again
  SHALL report nothing.
- **RPK-022** Each change of the search SHALL be reported, and the list SHALL show a text of the host, for example
  that it still searches.
- **RPK-023** On a narrow window the values SHALL stand below each other, the list SHALL stay inside the window, and
  on touch each row SHALL be at least 44 points high.
- **RPK-024** Without a handler the field SHALL NOT open.
- **RPK-025** Of the found records, the list SHALL build those in view (`ADV-045` for trees). The number of found
  records SHALL be shown and announced.

## Quality

- **Performance efficiency (capacity):** 100,000 records, of which only the rows in view are built (`RPK-004`,
  `RPK-025`).
- **Interaction capability (accessibility):** 0 actions need a pointer (`RPK-020`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the host gives records, the user types a search. *Denial of
service:* records and columns are limited (`RPK-004`), and only rows in view are built (`RPK-025`). *Information
disclosure:* the debug output of the draft does not contain the search. Values are drawn as plain text. *Spoofing*,
*tampering*, *repudiation* and *elevation of privilege* do not apply.

**Data and class:** records of the host, possibly personal, in memory only. **Retention and deletion:** nothing is
stored; closing the list drops the search. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
