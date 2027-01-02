# latex-workbench: overview (feature, v1)

Non-normative. Requirements (`LTX-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

An application lets its users write LaTeX. They see what is wrong at the line where it is, jump between a page and its source, and look at
a formula at once (F-160).

## Scope and non-goals

1. **Editor:** `LatexEditor` with the numbers of the lines, signs at lines with problems, a list of them, suggestions and a help.
2. **Log:** `read_latex_log` reads what LaTeX wrote.
3. **Pages:** `PageSync` reads a SyncTeX file; `PageView` shows a place and reports one.
4. **Quick look:** the formula at the caret, and a drawing where the application has a reader for it.

**Non-goals:** running LaTeX, files, rights and packages, which belong to the application; unpacking the SyncTeX file; a list of all
commands of all packages.

## Success criteria

- A user finds an unknown command from the list of problems with one press.
- From a place on the page they come to its line, and back.
- A bracket that stays open is named while they write.

## Assumptions and dependencies

- The application runs LaTeX with `-synctex=1` and `-file-line-error` or without it; both kinds of errors are read.
- Formulas are set by `math-typesetting@v1`, pages shown by `page-view@v1`, and the field comes from `edit-beside@v1`.

## Decisions and alternatives

- **The application runs LaTeX.** The library starts no programs and works in the browser too. The alternative, a program of its own,
  would bring its packages and its risks along.
- **Problems follow the text.** A build takes seconds, and the user goes on writing. Signs that stand at wrong lines would mislead.
- **The check needs no program.** Brackets and environments are most mistakes while writing, and they can be found by reading.
- **The quick look shows one piece.** It is right at once. A whole page would need LaTeX.

## Risks

| Risk | Level | Response |
|---|---|---|
| Logs differ between programs and packages | medium | Any text is a log; what is not known is left out |
| The quick look sets a formula in another way than the packages of the user | medium | It names the reason if it cannot; the pages are what counts |
| A very long source is slow to draw | low | Limits, and a field that says so |

## Open points

| Point | Who decides | By when |
|---|---|---|
| Trial on real phones | the owner | before the release of v1.1.0 |

## Release and rollback

Additive, in a feature of its own. It is taken back by a release without it.
