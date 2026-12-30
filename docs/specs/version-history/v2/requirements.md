# version-history: requirements (feature, v2)

Normative, *EARS* style. IDs `VHI-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Versions

- **VHI-001** The host SHALL own the versions and their content. The library SHALL store and change none of them, and
  SHALL read no clock.
- **VHI-002** A version SHALL have an identity, a time in the words of the host, an optional author, an optional note
  and a mark for the present one. The history SHALL show the versions in the order of the host.

## Records

- **VHI-010** Two records SHALL be compared by the identities of their fields. Each field SHALL be the same, changed,
  only in the earlier or only in the present version. The order of the fields SHALL be no difference.
- **VHI-011** The result SHALL have the order and the names of the present version. A field that only the earlier
  version has SHALL stand behind the field that it followed there.
- **VHI-012** An identity that occurs twice in one record SHALL give `duplicate_id`.

## Texts

- **VHI-020** Texts SHALL be compared by line, and changed lines by word. The history SHALL say that there is no
  difference only if every byte is the same. If only the characters at the ends of the lines differ, it SHALL say that.
- **VHI-021** A null character in a text SHALL hide no difference; it SHALL be drawn as a visible sign.
- **VHI-022** If one of the texts is larger than `document_bytes`, then the comparison SHALL give `limit_exceeded` and
  compare nothing.
- **VHI-023** The host SHALL be able to compare in a thread of its own and to hand the result over.

## Choosing

- **VHI-030** WHEN the user chooses a version that is not chosen, the history SHALL report it with a new `RequestId`
  and SHALL show it as loading until the host answers.
- **VHI-031** An answer SHALL count only for the open request. Any other SHALL change nothing and give `Stale`.
- **VHI-032** WHEN the user chooses another version before the answer, the history SHALL first report the open request
  as cancelled.
- **VHI-033** The list and the comparison SHALL each show loading, empty and failed with the reason of the host.
  Without a chosen version, with the present one chosen, or if the chosen one is gone from the list, the history SHALL
  say so in words.
- **VHI-034** The list SHALL be one stop of the Tab key. Up, Down, Home and End SHALL choose, and SHALL stop at the ends.

## Restoring

- **VHI-040** WHEN the user asks to restore a version, the history SHALL ask first, naming the time of the version.
  Cancel and Escape SHALL report nothing.
- **VHI-041** WHEN the user confirms, the history SHALL report `Restore` once and SHALL offer no other restoring until
  the host answers.
- **VHI-042** The host SHALL keep the present version before it restores another, and SHALL check itself whether the
  user may do so.
- **VHI-043** WHEN the host answers that it restored the version, the history SHALL say so and choose no version. If the
  host refuses, the history SHALL show the reason and keep the choice.
- **VHI-044** An answer without an open restoring SHALL change nothing and give `Stale`.
- **VHI-045** The present version, a history that the host makes not restorable, and one without a handler SHALL offer
  no restoring. While no comparison shows, restoring SHALL do nothing.

## Look and use

- **VHI-050** The list SHALL stand beside the comparison, or above it where the host asks for that. Both SHALL then
  have the whole width.
- **VHI-051** Distances, colors and type SHALL come from the design layer. Separate controls SHALL stand apart by
  `space.related`.
- **VHI-052** Each difference SHALL be told by color and by one more sign: in texts by the column or the side of the
  line number, in records by words.
- **VHI-053** Each line, field and control SHALL have a name for assistive technology that states its difference. Each
  action SHALL work with the keyboard alone, showing folded lines included.
- **VHI-054** What is alike SHALL be folded at first, and one button SHALL show and hide it. A text SHALL be shown in
  one column or side by side.

## Quality

- **Performance efficiency (capacity):** a list of 2,000 versions and texts of 20,000 lines build fewer than 2,500
  elements at a time (`VHI-060`).
- **Interaction capability (accessibility):** 0 actions need a pointer (`VHI-034`, `VHI-053`).
- **Reliability (fault tolerance):** 0 late answers change what shows (`VHI-031`, `VHI-044`).

- **VHI-060** The history SHALL build only the versions, fields and lines in view.
- **VHI-063** If a text holds more marks on letters than `marks` of `document-viewer@v3` allows, counting 4,096 bytes of each
  line, then the comparison SHALL give `limit_exceeded` with the name `paragraph_effort` and compare nothing.
- **VHI-062** If the texts of the versions and fields in view cost far more to lay out than their length,
  by the measure `paragraph_effort` of `document-viewer@v3`, then the history SHALL show only the beginning of them and an ellipsis.
  Whether two versions differ SHALL still be told from the whole texts. An everyday text of up to 3,000 characters that is
  alone in view SHALL be shown whole.

## Security and data

- **VHI-061** The debug output of the state and of a comparison SHALL hold no content of a version.

Versions, authors, notes and contents are data of the host, possibly personal; they are held in memory only and are not
stored, sent or logged. All texts are drawn as plain text; nothing in them is run or opened. *Denial of service:* texts
have a limit (`VHI-022`), the search for differences is bounded by Rune, only what is in view is built (`VHI-060`), and slow texts are shown in part (`VHI-062`);
the host limits the number of versions and fields of untrusted data. *Elevation of privilege:* the history hides
restoring but grants nothing; the host checks each request (`VHI-042`). No secrets, authentication or cryptography.
