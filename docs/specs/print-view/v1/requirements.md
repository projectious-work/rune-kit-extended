# print-view: requirements (feature, v1)

Normative, *EARS* style. IDs `PRT-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## The host

- **PRT-001** The host SHALL own the document. The library SHALL draw the pages, and SHALL open no printer, dialog or file.
- **PRT-002** WHEN the document or the paper changes during a print, the print SHALL end.

## Pages

- **PRT-010** A page SHALL have the size and the margin of `PageSetup`. At its foot SHALL stand the title of the document
  and "Page n of m".
- **PRT-011** Pages SHALL be drawn with the light neutral `Kit` unless the host gives another one.
- **PRT-020** A heading SHALL stand on the page of what follows it. Text SHALL break between words, and a line that is alone
  longer than the width within a word.
- **PRT-021** Every row of a table SHALL be printed, in the order of the host, with the titles on every page. Numbers SHALL
  stand at the right. Numbers, dates and yes or no SHALL read as in the tables on screen, in the locale and language of the `Kit`.
- **PRT-022** If the columns do not fit, they SHALL become narrower down to `least_share`. If that is not enough, the other
  columns SHALL follow beside the first one on the same or on further pages.
- **PRT-023** A plan SHALL print each task with its title, dates and bar, the progress, the links, the calendar and today,
  if the host names them. It SHALL take the width of the page, or go on beside itself if the host names the width of a day.
- **PRT-024** A picture larger than what its page and the headings above it leave SHALL be made smaller with its shape kept. Its words SHALL stand below it.

## Formulas

These requirements hold where the feature `math` is on.

- **PRT-030** A formula of its own SHALL stand in the middle of its line and SHALL be made smaller if it is wider than the page. Where the
  host asks for it, `$...$` in headings, texts and points SHALL be set on the line of the text; otherwise the dollar signs SHALL stay,
  because texts may hold amounts. A formula that cannot be read, and one in a text that is wider than its line
  or higher than a page, SHALL be printed as it is written.
- **PRT-031** A line with a tall formula SHALL get the height that it needs, and SHALL NOT be cut by the edge of a page. Of the formulas of
  a document, those after the first `formulas` SHALL stay as they are written.

## Printing

- **PRT-040** WHEN the user prints, the view SHALL report `Started`, each page once in order, and `Finished`. A page SHALL
  look as in the preview.
- **PRT-041** WHEN the print is stopped, by the user or by other paper, the view SHALL report `Cancelled` and no further
  page.
- **PRT-042** If a page cannot be drawn, then the view SHALL report `Failed` with its number and stop.
- **PRT-043** The pages SHALL become one PDF file of their size. Equal pages SHALL give equal bytes.

## Use

- **PRT-050** The user SHALL be able to choose the paper among those that the host offers, the orientation and the page. The
  preview SHALL be as wide as its room at most.
- **PRT-051** Each control SHALL have a name and work with the keyboard. The number of the page and the progress SHALL be
  announced.

## Limits

- **PRT-060** If a document exceeds a limit of `limits`, then the state SHALL give `limit_exceeded` and keep the one before.
  If it has too many pages, the view SHALL say so in words and print nothing.
- **PRT-061** An empty document SHALL have one page.

## Quality

- **Functional suitability (completeness):** 0 rows of a table are missing on paper (`PRT-021`).
- **Performance efficiency (resource utilization):** 1 picture of a page is held at a time (`PRT-040`).

## Security and data

The document is data of the host, possibly personal; it goes to the host as pictures and nowhere else. The PDF file holds
the title, but no user, time or path. *Denial of service:* limits (`PRT-060`). Debug texts hold no content. Nothing in a
text is run or opened. No secrets, authentication or cryptography.
