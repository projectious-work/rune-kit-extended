# page-view: requirements (feature, v1)

Normative, *EARS* style. IDs `PGV-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Pages

- **PGV-001** The view SHALL show the pages one below the other, each centered and with its own size, and SHALL tell the page
  that is read.
- **PGV-002** The user SHALL be able to go to a page by its number or by the name that the document gives it, to the next and
  the previous one, and to a named part.
- **PGV-003** Pages SHALL show at the width of the window, whole, or at a share from 10 to 800 percent. A change of the size
  SHALL keep the place that is read.

## Provider

- **PGV-010** `PageDocument` SHALL refuse no pages, more than 20,000, a side that is not between 1 and 14,400 points, more
  than 5,000 parts, and parts that are not in order.
- **PGV-011** The view SHALL hand the search text to the host and SHALL go from match to match in the order of the document,
  starting where the user reads. WHEN the matches arrive, the first of them SHALL come into view. More than 10,000 matches SHALL be refused; a place SHALL be cut to its page.
- **PGV-012** Each page SHALL be a document for assistive technology with its number and its text. The user SHALL be able to
  read the text instead of the page.
- **PGV-020** The view SHALL ask for the pages in view and one before and after them, with a `RequestId` and the pixels for
  each point. A page that failed SHALL show the reason of the host and a way to ask again.
- **PGV-021** An answer to another request SHALL change nothing and give `Stale`. A picture of more than 40 million pixels
  and a text of more than 200,000 bytes SHALL be refused.
- **PGV-022** A page SHALL be asked for again when it has to be more than a fifth sharper. The old picture SHALL stay until
  then.

## Look and use

- **PGV-030** The view SHALL keep the pictures of no more than six pages before and after those in view, and
  SHALL forget the farthest of them while all pictures together have more than 160 million pixels. The pages in view stay.
- **PGV-031** Distances, colors and type SHALL come from the design layer, texts from `ViewerMessages`. Everything SHALL fit
  into 360 points, and WHERE the `Kit` has touch sizes, every control SHALL be at least 44 points high and wide.
- **PGV-032** WHERE the host gives a notice, it SHALL stand above the pages.
- **PGV-040** Every action SHALL work with the keyboard. On the pages Left, Right, Home and End SHALL go to other pages, and
  Ctrl or Cmd with plus, minus and 0 SHALL change the size.

## Quality

- **Performance efficiency (capacity):** besides the pages in view, a document of 20,000 pages holds at most
  12 pictures and 160 million pixels in all (`PGV-030`).
- **Interaction capability (accessibility):** 0 actions need a pointer (`PGV-040`).
- **Reliability (fault tolerance):** 0 late answers change what shows (`PGV-021`).

## Security and data

A document of a stranger is untrusted, and so is what a provider makes of it. *Denial of service:* `PGV-010`, `PGV-011`,
`PGV-021` and `PGV-030` bound sizes, answers and memory. *Elevation of privilege:* the library runs no code of a document and
opens no link; the provider belongs to the host, which should run it with few rights. *Information disclosure:* debug output
holds neither text nor search.

**Data and class:** what the document holds; class set by the host. It is held in memory only. **Secrets, authentication,
cryptography:** none.
