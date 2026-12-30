# math-typesetting: requirements (feature, v1)

Normative, *EARS* style. IDs `MTH-NNN` are unique in this slug and never reused.

## Setting

- **MTH-001** The library SHALL set formulas in the notation of `setting.notation`, within a line and on a line of its own.
- **MTH-002** Exponents, indices, fractions, roots, limits, brackets and tables SHALL stand where the rules of TeX put them, as KaTeX does.
- **MTH-003** A formula SHALL tell its width, its height above and its depth below the baseline, and the origin of every letter SHALL lie within them.
- **MTH-004** The sign of a root SHALL reach from the line above to the foot of what is in it, at every height.
- **MTH-005** The fonts SHALL be those of `setting.fonts`, part of the program. Nothing SHALL be loaded.
- **MTH-006** A letter that these fonts lack SHALL come from the font of the text around, with the room that it needs.
- **MTH-007** A part without a color of its own SHALL have the color of the text around.

## Limits and errors

- **MTH-010** If parts lie deeper in each other than `limits.depth` and `limits.tables_in_each_other` allow, the library SHALL refuse the
  formula before it is read. Every formula that passes SHALL be set with a stack of 1 MB.
- **MTH-011** If a formula defines a command, the library SHALL refuse it.
- **MTH-012** If a formula exceeds the other `limits`, the library SHALL refuse it.
- **MTH-013** Every text SHALL be read or refused within 100 ms in a release build. No text SHALL end the program.
- **MTH-014** If a text is no formula, the library SHALL tell the kind of the mistake and, where it is known, its place. The place SHALL lie
  between whole letters and be empty at the end of a text that goes on.

## Within a text

- **MTH-020** A formula within a text SHALL stand between `$` signs or `\(` and `\)`, one on a line of its own between `$$` signs or `\[` and `\]`.
  A `$` before a space, or one that ends before a digit or after a space, SHALL be no formula. `\$` SHALL be a dollar sign.
- **MTH-021** No word of a text SHALL be lost: a formula that cannot be read, and each one beyond `limits.formulas_of_a_text`, SHALL stay as it
  is written.
- **MTH-022** A formula within a line SHALL stand on its baseline. `math_line_size` SHALL tell the size of a line before it is built.
- **MTH-023** A formula of its own that is wider than its room SHALL scroll sideways, and nothing of a letter SHALL be cut off.

## Voice, files and notices

- **MTH-030** A formula SHALL have words, in English or, with the German `Kit`, in German, that say where each part ends.
- **MTH-031** A formula of its own SHALL be a picture with these words as its name. A text with formulas SHALL be read as one sentence.
- **MTH-040** Letters and lines SHALL be drawn as curves and be curves in a file of SVG or PDF. No line SHALL be thinner than
  `sizes.least_line`.
- **MTH-041** The library SHALL give the host the license texts of `setting.notices`.

## Quality

- **Performance efficiency (time behaviour):** a formula is set once while it is shown, and later frames take it from memory (`MTH-013`).
- **Interaction capability (accessibility):** words for each formula (`MTH-030`, `MTH-031`); nothing is said by color alone.
- **Compatibility:** the notation is that of KaTeX, so texts from Markdown files and web pages can be taken over.

## Security and data

Formulas may be hostile: length, depth, number of signs and size are bounded (`MTH-010` to `MTH-013`), and commands cannot be defined.
Links and pictures in a formula open and load nothing. An error names only a command of the formula. Nothing is read, written, sent or logged.
