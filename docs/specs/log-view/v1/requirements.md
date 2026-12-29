# log-view: requirements (feature, v1)

Normative, *EARS* style. IDs `LOG-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them. **A line** is what the log made of an entry of the host. **The end** is the last shown line.

## Log

- **LOG-001** The log SHALL give each entry a number that rises by one from 1, in the order of arrival, and SHALL NOT use a
  number again, also after it was cleared.
- **LOG-002** When a line takes the log above the lines or bytes of `limits`, the oldest lines SHALL go until it fits. The newest
  line SHALL stay in any case.
- **LOG-003** A filter SHALL show the lines that have at least its level and, if one is given, its source. With `only_matches`
  and a query, it SHALL show only lines in which the search finds something. Changing it SHALL apply to all kept lines.
- **LOG-004** The search SHALL look for the query in the source and in the whole text of a line, whatever the case of letters.
  White space around the query SHALL not count, nor letters after `query_letters`. An empty query SHALL find nothing. The work of a search SHALL
  grow with the length of the text only.

## Foreign text

- **LOG-010** Control sequences for a terminal (*ECMA-48*) SHALL be taken out of every text. Of one that is not finished, only its
  start SHALL go, so that it hides no words. Where a finished one held words, such as a title or the address of a link, `hidden` SHALL
  stand in their place.
- **LOG-011** Characters of `unseen` in `action-approval@v1` SHALL be shown by their code as `ACA-022` says. Spaces at the start of
  a text SHALL stay; white space at its end SHALL go. Time and source SHALL become one line.
- **LOG-012** A text above `entry_bytes` SHALL be cut at a character boundary before it is read. The line SHALL know how many bytes
  are missing, and its details SHALL say so.
- **LOG-013** The search field SHALL keep the first `query_letters` letters of what is pasted. No text within the limits SHALL hold the window for longer than the measure under "Quality".

## Display

- **LOG-020** Each shown line SHALL be one row with its level as sign and word, its time, its source and the first line of its
  text, up to `row_letters`. When the text goes on, the row SHALL say by how many lines. A level SHALL never be told by colour alone.
- **LOG-021** The selected line SHALL be shown whole in the details, with its number, a button that copies it with level, time and
  source, a button that narrows the log to its source or ends that, and one that closes them.
- **LOG-022** While there is a query, the view SHALL mark its matches in the rows, say at which match of how many the selection is,
  and lead to the match before and after. The search SHALL go on at the other end. `Enter` in the field SHALL lead to the next match,
  `Shift+Enter` to the one before.
- **LOG-023** The view SHALL offer the least levels of `level_choice`. While a source filter is set, it SHALL offer to end it above
  the lines.
- **LOG-024** In the list, the keys of `keys` SHALL select a line and bring it into view. A press on a row SHALL select it, a press
  on the selected row SHALL select none, and the keys SHALL go on from the pressed row.
- **LOG-025** The view SHALL say how many lines are shown of how many. Without lines, and when the filter hides all, it SHALL say
  so; in the second case it SHALL offer to show all.

## Following

- **LOG-030** While the end is in view, the view SHALL stay at the end when lines arrive. When the user scrolls up or selects a
  line that is not at the end, it SHALL stop following.
- **LOG-031** While the log is full and the view follows, dropping the oldest lines SHALL NOT move the view from the end.
- **LOG-032** While it does not follow, the view SHALL offer a button that leads to the end and says how many lines have arrived
  since. Pressing it SHALL follow again.

## Access and texts

- **LOG-040** Every text SHALL come from `OperationsMessages` or from a line. The list SHALL be a list box, each row an option whose
  name holds level, time, source, text and the number of further lines. New lines SHALL NOT be announced one by one.
- **LOG-041** Only the rows in view SHALL be built.
- **LOG-042** With `compact`, everything SHALL fit into 390 points, and each control SHALL be at least as high as the target size
  of the design layer.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Performance efficiency: capacity | 20,000 lines with a search are drawn with fewer than 100 rows built | `LOG-041` |
| Performance efficiency: time behaviour | five hostile texts of up to 60,000 characters are laid out in under 4 seconds each, in a build without optimization | `LOG-013` |
| Performance efficiency: time behaviour | 3,200,000 characters that all look like the start of the query are searched in under a second, in a build without optimization | `LOG-004` |
| Interaction capability: operability | 100 % of the actions work without a pointer | `LOG-022`, `LOG-024` |

## Security and data

- **LOG-050** The debug output of an entry and of a line SHALL hold no text of them.

**External surfaces and trust boundaries (*STRIDE*):** every entry is untrusted input, also because services write what others
sent to them.

| Threat | Control |
|---|---|
| *Spoofing*: a text pretends to be a line of its own or of another level | One row for each entry (`LOG-020`), level and source from the host's fields only |
| *Tampering*: a text steers the view or hides signs | `LOG-010`, `LOG-011` |
| *Repudiation* | Not the task of a view; the host keeps the origin of its log |
| *Information disclosure* | The host SHALL leave secrets out of the entries. The library writes no log and copies only on request |
| *Denial of service*: huge or endless input | `LOG-002`, `LOG-012`, `LOG-013`, `LOG-041` |
| *Elevation of privilege* | Links in a line are plain text; the view runs nothing |

**Data and class:** log lines, in memory only; class set by the host. **Retention and deletion:** lines go with the limit, with
`clear` or with the state. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
