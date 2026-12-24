# linked-workbench: requirements (feature, v1)

Normative, *EARS* style. IDs `LWB-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Page

- **LWB-001** The gallery page `workbench` SHALL show the panels of `panels` in one `Dashboard`, in which the user can
  move, resize, close and restore them by pointer and keyboard.
- **LWB-002** The records SHALL be made up, as many as `records` says, and the same on every run and platform.

## Linked record

- **LWB-010** The linked record SHALL be the row of the grid's cursor when that row is selected, otherwise the first
  selected row, and none when the grid reports an empty selection. It SHALL be held as the selection of one
  `LinkContext`.
- **LWB-011** The linked record SHALL be kept by identity through sorting, filtering and editing.
- **LWB-012** While a filter or the search hides the linked record, it SHALL stay linked, and the page SHALL say that
  it is hidden.

## Answers

- **LWB-020** When the linked record changes, the page SHALL ask for its history and for its note, each with a request
  identity that increases. Selecting the same record again SHALL ask for nothing.
- **LWB-021** An answer SHALL be applied only if its request identity is the one that its part waits for. Otherwise it
  SHALL be discarded, the parts SHALL stay unchanged and the page SHALL say so.
- **LWB-022** While a part waits, it SHALL show its loading state. A panel SHALL never show data of one record under
  the name of another.
- **LWB-023** If a part's answer is a failure, then the part SHALL show the reason, and a control to retry SHALL stand
  beside the record's name, so that a low panel does not cut it off. Retry asks again with a new request identity.
- **LWB-024** While *Hold answers back* is on, the page SHALL list the held requests and let the user deliver or fail
  each, in any order. While it is off, each request SHALL be answered at once; turning it off SHALL deliver the held
  ones in the order they were asked. No clock and no network SHALL take part.
- **LWB-025** The list SHALL hold at most `held_requests`; above that the oldest one that no part waits for SHALL be
  dropped.

## Editing

- **LWB-030** When the host accepts an edit, an undo or a redo, the chart and the names in the panels SHALL show the new
  values at once, without a new request.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the page has none of its own: records, histories and notes are
made up in the program (`LWB-002`), and no network takes part (`LWB-024`). *Tampering:* an answer that no part waits
for is discarded (`LWB-021`). *Denial of service:* the held requests are limited (`LWB-025`). *Information
disclosure:* no panel shows data of one record under the name of another (`LWB-022`). *Spoofing*, *repudiation* and
*elevation of privilege* do not apply: one process, no accounts.

**Data and class:** made-up customers, class public. **Retention and deletion:** nothing is stored. **Secrets,
authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
