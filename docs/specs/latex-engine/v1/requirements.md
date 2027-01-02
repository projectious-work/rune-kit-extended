# latex-engine: requirements (feature, v1)

Normative, *EARS* style. IDs `LXE-NNN` are unique in this slug and never reused. Names and values are in `interfaces.toml`, which
prevails for them. "The original" is pdfTeX 1.40.25 with the same files, started as
`pdftex -ini -etex -interaction=nonstopmode`, or with a stored state instead of `-ini -etex`.

## Running a document

- **LXE-001** `run` SHALL carry out the commands of TeX, e-TeX and pdfTeX that the catalog does not list under `left_out`, as the original
  does, and SHALL return an `Outcome` for every source, also for one with mistakes.
- **LXE-002** The pages that a document ships out SHALL stand in `Outcome::drawing` in that order. The lines, page breaks and places SHALL
  be those of the original, to within 0.01 points, apart from what the catalog lists under `differs`, `left_out` and `stand_in`. Pages that
  were finished SHALL stand there whatever the reason for the end is.
- **LXE-003** IF a document has a mistake, THEN the engine SHALL add `<line>: <message>` to `Outcome::errors`, repair it as the original does,
  and go on, unless the original ends there, as with a missing file for `\input`; then the run SHALL end with `Stop::Fatal`. The line is counted from 1 in the file that is being read, and the message is that of the original without `! ` and the full
  stop. With the mistake that makes it `errors_most` in the whole run, the run SHALL end with `Stop::Fatal`.
- **LXE-004** `Outcome::log` SHALL hold what the original writes to its log and the screen, once where it writes it to both, apart from what the
  catalog lists under `log`.
- **LXE-005** The engine SHALL get every file from `Host::read` and give every file that the document writes to `Host::write`. For
  `\input`, `\openin` and the like, `Host::read` or `Host::size` gets the name first with `.tex` added and then as the document says it.
- **LXE-006** IF the host has no metrics, outlines or picture for a name, THEN the run SHALL go on and the place SHALL stay empty. IF it has
  none for `\input`, THEN the run SHALL end with a mistake and `Stop::Fatal`, as the original does. In both cases the name SHALL stand in
  `Outcome::missing`, once: for `\input` as the document says it, otherwise the name that the host was asked for last, such as `cmr10.pfb`.
- **LXE-007** WHEN a document ends with `\dump`, `Outcome::format` SHALL hold the state. A later `Job` with that state SHALL begin where the
  dump was made.
- **LXE-008** IF a byte of `Job::format` is not as it was, or it comes from a version with other commands or from a job with the other value of
  `bytes`, THEN the run SHALL end with `Stop::Format` and no page.
- **LXE-009** WHERE `Job::bytes` is true, each byte of the source and of every file SHALL be a sign of its own, as the files of LaTeX expect it
  from pdfTeX; otherwise they SHALL be read as UTF-8, and a line that is no UTF-8 byte by byte.
- **LXE-010** The same job with the same answers of the host SHALL give the same outcome.

## Pages

- **LXE-020** All lengths of a `Drawing` SHALL be PostScript points, with `y` downwards from the upper left corner of the page, apart from those
  of a `Glyph` and the square of a picture, which the catalog describes.
- **LXE-021** Letters SHALL have their outlines from the Type 1 font that `pdftex.map` names, or from the parts of a virtual font.
  `Glyph::text` SHALL say what a letter means where the font or `glyphtounicode.tex` tells it.
- **LXE-022** IF one of the fonts under `stand_in` has no outlines, THEN Latin Modern SHALL stand in for it, with the widths of the font that
  the document names.
- **LXE-023** Commands of PDF that a document writes with `\pdfliteral`, and those of included PDF files, SHALL become items: areas, lines,
  shadings, patterns, text, pictures, masks, groups and the kinds of mixing.
- **LXE-024** PNG and JPEG files SHALL be handed on unchanged in `Drawing::pictures`. Pictures inside PDF files SHALL be there as whole PNG or
  JPEG files.
- **LXE-025** Links with their frames, named places and the table of contents beside the document SHALL stand in the drawing.

## Showing pages

- **LXE-030** WHERE the feature `latex-engine` is on, `Sheet::all` SHALL get the pages of a drawing ready, and `SheetView` SHALL show one of
  them on white at any scale, with its letters as outlines and the frames of its links.
- **LXE-031** The user SHALL be able to select and copy the text of a page. `Sheet::text` SHALL give it line by line, with a line feed between
  two lines. A gap of more than 0.14 times the size of the font SHALL give one space.
- **LXE-032** WHERE the host gives `on_link`, each link SHALL have the role `link` and report its `Target` when it is pressed.
- **LXE-033** WHERE the host gives `pictures`, the picture files SHALL be drawn with the pixels it returns; otherwise their place SHALL stay
  empty.
- **LXE-034** Areas under masks, in groups and with the kinds of mixing SHALL have the colors that PDF asks for, within 3 of 255 for each part in
  the middle of an area, apart from what the catalog lists under `differs`.
- **LXE-035** `PageContent::drawn` SHALL let the page view show such pages instead of pictures.

## Quality

- **Performance efficiency (time behaviour):** a document of 10 pages of text with a stored state is ready in at most 1 second on the
  reference desktop of the architecture, and a page of it in at most 16.7 ms after that (`LXE-007`, `LXE-030`).
- **Functional suitability (functional correctness):** of the documents of `compared`, at least 99 in 100 give the same boxes on every page
  as the original (`LXE-002`).
- **Reliability (fault tolerance):** 0 documents, fonts, pictures or stored states stop the application (`LXE-041`).
- **Flexibility (installability):** without the feature the library has 0 more packages and modules (`LXE-045`).

## Security and data

Documents, fonts and pictures may come from others. The engine holds them in memory only. No secrets, authentication or cryptography; the
MD5 sum of `\pdfmdfivesum` tells files apart and protects nothing.

- **LXE-040** The engine SHALL NOT read or write a file, open a connection, read a clock or start a program. `\write18` SHALL do nothing.
  The host decides what each name means, and the documentation of `Host` SHALL say that names come from the document.
- **LXE-041** *Denial of service:* no input SHALL cause a panic or use up the stack, in a program with or without checks for overflow, WHILE the
  thread has the stack that the catalog names under `stack`.
- **LXE-042** IF a run goes over a limit of `limits` or `fixed_limits`, THEN it SHALL end with `Stop::Limit` and the name that the catalog gives
  there.
- **LXE-043** WHEN `Host::goes_on` answers false, the run SHALL end with `Stop::Host`. WHILE a document runs, the host SHALL be asked at least
  once in each 100,000 steps, but not within one paragraph. Getting the pages ready after that asks nobody; `drawings` bounds it.
- **LXE-044** Getting the pages of a document ready SHALL take at most `cut_most` pieces of work in all; after that, areas SHALL be drawn whole.
- **LXE-045** The feature `latex-engine` SHALL NOT be among the default features. WHERE it is off, nothing of the engine SHALL be compiled.
- **LXE-046** The engine SHALL contain no source of pdfTeX, dvipdfmx, MetaPost or another program under the GPL.
- **LXE-047** The engine SHALL compile for every `target` of the architecture, the browser and phones among them.
