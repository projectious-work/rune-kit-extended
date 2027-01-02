# latex-workbench: requirements (feature, v1)

Normative, *EARS* style. IDs `LTX-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which prevails for
them.

## What the program found

- **LTX-001** `read_latex_log` SHALL give each error, warning and badly filled line with its file, its line and the words of the
  source where the log has them.
- **LTX-002** Any text SHALL be a log. Lines that the program broke SHALL be joined again. Of too many notes the errors SHALL stay.

## Pages and lines

- **LTX-010** `PageSync` SHALL give for a line its place on a page, and for a place the line that made it. IF a line made nothing,
  THEN the place SHALL be that of the next line that did, and after all of those that of the last one.
- **LTX-011** IF a text is no SyncTeX file or is beyond the limits, THEN `parse` SHALL give an error. Single odd lines SHALL be left
  out.

## Without a build

- **LTX-020** `check_latex` SHALL find brackets, environments and formulas that stay open or close nothing. It SHALL leave remarks
  and environments with plain text aside.
- **LTX-021** `latex_piece` SHALL give the formula or drawing at the caret, each byte of it with its place in the source.
- **LTX-022** `suggest_latex` SHALL give what can stand at the caret: commands, environments, the end of what is open, names of
  labels and works, and within a formula its parts.

## Editor

- **LTX-030** The editor SHALL show the numbers of the lines, and a sign at each line with a problem, whose words a pointer and
  assistive technology get. A list SHALL have all problems, and a press on one SHALL bring its line into view with the caret in it.
- **LTX-031** WHEN the user changes the text, the problems of the open file SHALL stay at their lines, also those of a build that
  ran meanwhile, and the editor SHALL say that the pages show an earlier text.
- **LTX-032** WHEN the user asks for it, the editor SHALL report the line of the caret; the page view SHALL show a place that the
  application gives and report a place that the user chooses. Both SHALL work with a pointer, a finger and the keys.
- **LTX-033** WHILE the caret stands in a formula, the editor SHALL show it set. IF it cannot, THEN it SHALL say why. A drawing
  SHALL be shown by what the application gives for it, or else by the reader for TikZ where the library has it, with the styles,
  colors and commands that count where it begins. The editor SHALL say what of a drawing it leaves out, and how much.
- **LTX-034** WHILE a build runs, the editor SHALL NOT ask for another one.
- **LTX-035** WHEN the user chooses a problem of another file, the editor SHALL ask the application to open it.
- **LTX-036** Debug output of the state SHALL hold no text.

## Quality

- **Interaction capability (operability):** everything works with the keys.
- **Interaction capability (accessibility):** a problem is told apart by its sign and its name, never by its color alone.
- **Performance efficiency (capacity):** the limits are in `interfaces.toml`.

## Security and data

A log, a SyncTeX file and a source may come from others. The readers take nothing beyond their limits and run nothing. Paths in them are
names only: the library opens no file, and the application checks what it opens for `OpenFile`. Their texts show as plain text, shortened
where laying them out would take long. Debug output follows `LTX-036`. Running LaTeX is the work of the application, which has to
shut it in. No secrets, authentication or cryptography.
