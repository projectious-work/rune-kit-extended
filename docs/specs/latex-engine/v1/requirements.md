# latex-engine: requirements (feature, v1)

Normative, *EARS* style. IDs `LXE-NNN` are unique in this slug and never reused. Names and values are in `interfaces.toml`, which
prevails for them. "The original" is pdfTeX 1.40.25 with the same files.

## Running a document

- **LXE-001** `run` SHALL carry out the commands of TeX, e-TeX and pdfTeX that the catalog does not list under `left_out`, as the original
  does, and SHALL return an `Outcome` for every source, also for one with mistakes.
- **LXE-002** The pages that a document ships out SHALL stand in `Outcome::drawing` in that order. The lines, page breaks and places SHALL
  be those of the original, to within 0.01 points.
- **LXE-003** IF a document has a mistake, THEN the engine SHALL add it to `Outcome::errors` with the line it was found in, repair it as the
  original does when nobody answers, and go on. After `errors_most` mistakes the run SHALL end with `Stop::Fatal`.
- **LXE-004** `Outcome::log` SHALL hold what the original writes to its log and the screen, apart from the lines at its beginning and its
  end about the program itself.
- **LXE-005** The engine SHALL get every file from `Host::read` and give every file that the document writes to `Host::write`. For
  `\input`, `\openin` and the like, `Host::read` or `Host::size` gets the name first with `.tex` added and then as the document says it.
- **LXE-006** IF the host has no metrics, outlines or picture for a name, THEN the run SHALL go on, the place SHALL stay empty, and the name
  of the file SHALL stand in `Outcome::missing`.
- **LXE-007** WHEN a document ends with `\dump`, `Outcome::format` SHALL hold the state. A later `Job` with that state SHALL begin where the
  dump was made.
- **LXE-008** IF `Job::format` is damaged or comes from a version with other commands, THEN the run SHALL end with `Stop::Format` and no
  page.
- **LXE-009** WHERE `Job::bytes` is true, each byte of a file SHALL be a sign of its own, as the files of LaTeX expect it from pdfTeX;
  otherwise files SHALL be read as UTF-8.
- **LXE-010** The same job with the same answers of the host SHALL give the same outcome.

## Pages

- **LXE-020** All lengths of a `Drawing` SHALL be PostScript points, with `y` downwards from the upper left corner of the page.
- **LXE-021** Letters SHALL have their outlines from the Type 1 font that `pdftex.map` names, or from the parts of a virtual font.
  `Glyph::text` SHALL say what a letter means where the font or `glyphtounicode.tex` tells it.
- **LXE-022** IF one of the fonts under `stand_in` has no outlines, THEN Latin Modern SHALL stand in for it, with the widths of the font that
  the document names.
- **LXE-023** Commands of PDF that a document writes with `\pdfliteral`, and those of included PDF files, SHALL become items: areas, lines,
  shadings, patterns, text, pictures, masks, groups and the kinds of mixing.
- **LXE-024** PNG and JPEG files SHALL be handed on unchanged in `Drawing::pictures`.
- **LXE-025** Links with their frames, named places and the table of contents beside the document SHALL stand in the drawing.

## Showing pages

- **LXE-030** WHERE the feature `latex-engine` is on, `Sheet::all` SHALL get the pages of a drawing ready, and `SheetView` SHALL show one of
  them on white at any scale, with its letters as outlines.
- **LXE-031** The user SHALL be able to select and copy the text of a page. `Sheet::text` SHALL give it line by line.
- **LXE-032** WHERE the host gives `on_link`, each link SHALL have the role `link` and report its `Target` when it is pressed.
- **LXE-033** WHERE the host gives `pictures`, the picture files SHALL be drawn with the pixels it returns; otherwise their place SHALL stay
  empty.
- **LXE-034** Areas under masks, in groups and with the kinds of mixing SHALL look as in PDF, apart from what the catalog lists under
  `differs`.
- **LXE-035** `PageContent::drawn` SHALL let the page view show such pages instead of pictures.

## Quality

- **Performance efficiency (time behaviour):** a document of 10 pages of text with a stored state is ready in at most 1 second on the
  reference desktop, and a page of it in at most 16.7 ms after that (`LXE-007`, `LXE-030`).
- **Functional suitability (functional correctness):** of the documents of `compared`, at least 99 in 100 give the same boxes on every page
  as the original (`LXE-002`).
- **Reliability (fault tolerance):** 0 documents, fonts, pictures or stored states stop the application (`LXE-041`).
- **Flexibility (installability):** without the feature the library has 0 more packages and modules (`LXE-045`).

## Security and data

Documents, fonts and pictures may come from others. The engine holds them in memory only. No secrets, authentication or cryptography; the
MD5 sum of `\pdfmdfivesum` tells files apart and protects nothing.

- **LXE-040** The engine SHALL NOT read or write a file, open a connection, read a clock or start a program. `\write18` SHALL do nothing.
  The host decides what each name means, and the documentation of `Host` SHALL say that names come from the document.
- **LXE-041** *Denial of service:* no input SHALL cause a panic, in a program with or without checks for overflow, WHILE the thread has the
  stack that `Limits::nested` asks for.
- **LXE-042** IF a run goes over a limit of `Limits`, THEN it SHALL end with `Stop::Limit` and the name of the limit, and give the pages that
  are finished.
- **LXE-043** WHEN `Host::goes_on` answers false, the run SHALL end with `Stop::Host`. WHILE a document runs, the host SHALL be asked at least
  once in each 100,000 steps, but not within one paragraph. Getting the pages ready after that asks nobody; `drawings` bounds it.
- **LXE-044** Getting a page ready SHALL take at most `cut_most` in all for a document; after that, areas are drawn whole.
- **LXE-045** WHERE the feature `latex-engine` is off, nothing of the engine SHALL be compiled.
- **LXE-046** The engine SHALL contain no source of pdfTeX, dvipdfmx, MetaPost or another program under the GPL.
