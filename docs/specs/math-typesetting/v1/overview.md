# math-typesetting: overview (feature, v1)

Non-normative. Requirements (`MTH-NNN`) are in `requirements.md`; names and limits in `interfaces.toml`.

## Goal

Users see mathematical formulas, written in the notation of TeX, in texts, documents and labels (roadmap F-130).

## Scope and non-goals

1. **Model** (`model.math`): reads and sets a formula, finds formulas in a text, says what is wrong and what a voice reads.
2. **View** (`view.math`): `MathView` for a formula of its own, `math_line` and `math_inline` for formulas within text.

Formulas in the document viewer, in the editors and in charts, and a field to write them, build on this interface in features of their own.

**Non-goals:** whole TeX documents, packages of LaTeX, commands that a formula defines, numbers of equations across a document, and lines
that break within a formula.

## Success criteria

- A formula looks as in a book or on a page with KaTeX, and is sharp at every size, on every screen and on paper.
- A formula stands on the line of the text around it, with digits as high as those of the text.
- A person who does not see the formula hears it in words, in English or German.
- No formula from others stops the window or makes it use much memory.

## Assumptions and dependencies

- The Cargo feature `math` is on. It adds the four crates of RaTeX and about 0.5 MB of fonts to the program.
- Rune draws outlines with its own renderer for letters, and `rune-font` reads the fonts.

## How others set formulas

| Program | How it works | What it means here |
|---|---|---|
| TeX and LaTeX | Every sign is a box with width, height and depth. The rules of Appendix G of the TeXbook stack them, with distances from the font | The model for all others; these rules are used |
| Matplotlib (*mathtext*) | A port of a part of these boxes to Python, with fonts of its own; for all of LaTeX it calls an installed one | A part of the commands is not enough, and no program may be started |
| KaTeX | The same rules in JavaScript, at once and without a second pass; own fonts with their measures | The basis: fast, complete enough and tested on many pages |
| MathJax 4 | More commands, more fonts, line breaks and a tree to explore by voice | Words for a voice are taken over; its size and its loading in the background are not |

## Decisions and alternatives

- **RaTeX instead of an own engine.** It ports KaTeX to Rust, and Rune uses the same version. An own engine would take months for the same
  picture. Its tall roots were wrong, so the library draws those itself (`MTH-004`).
- **Not the formulas of Rune Kit.** They come as pictures from a thread of their own, a moment late and without a reason when they fail. A voice
  gets no words, and an export only pixels.
- **Curves instead of pictures.** The same way that Rune draws letters. Areas of triangles were rejected, because thin parts of small
  letters fill up.
- **An own check before reading.** The reader calls itself for each part within a part. Deep texts would end the program, above all in a
  browser, so depth and length are checked first (`MTH-010`).
- **A dollar sign is not always a formula.** The rule is that of Pandoc, so amounts stay amounts (`MTH-020`).

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| How large is a formula? | On its own 1.21 times the text, as in KaTeX; within a line 1.1 times, so that digits match |
| Do labels of charts read formulas on their own? | No. The host turns it on for a chart, because a title may hold an amount in dollars |
| What happens to a formula that cannot be read? | In a text it stays as it is written; an own view gets the reason and its place |
| Do colors in a formula change with the theme? | No. A color that the author writes stays; everything else has the color of the text |

## Risks

| Risk | Level | Response |
|---|---|---|
| A new version of RaTeX sets something differently | low | The version is fixed; tests check places, and pictures were compared with KaTeX 0.19 |
| Hostile formulas take long or end the program | medium | Limits before and after reading (`MTH-010` to `MTH-013`), tested with a stack of 1 MB |
| Signs from other writing systems look foreign in a formula | low | They come from the font of the text and are measured with it (`MTH-006`) |

## Open points

| Point | Who decides | By when |
|---|---|---|
| Look at the page "Formulas" in Safari and on the Mac | Bernhard | joint review before v1.0 |

## Release and rollback

The feature is new and off unless it is turned on. It is taken back by a release without it; no stored data depend on it.
