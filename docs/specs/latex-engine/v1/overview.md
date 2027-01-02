# latex-engine: overview (feature, v1)

Non-normative. Requirements (`LXE-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

An application shows a LaTeX document at once, on every platform and without a LaTeX program beside it (F-166). Until now the library had
formulas, and drawings from a small part of TikZ. A document needs more: page breaks, numbers, tables, bibliographies and the packages
that its author chose.

## Scope and non-goals

1. **The engine:** TeX, e-TeX and the commands of pdfTeX that LaTeX and its packages use. It runs the original files of LaTeX.
2. **Pages:** letters as outlines of their fonts, colors, drawings, included pictures and PDF files, links.
3. **A page as a view:** at any scale, with text to select and links to press.
4. **A switch:** the feature `latex-engine`.

**Non-goals:** Lua and OpenType fonts as in LuaLaTeX, writing PDF files, starting other programs, an editor, and handing out LaTeX itself.
What else is missing stands under `left_out` in the catalog.

## Success criteria

- The documents under `compared` look as with pdfLaTeX.
- A change in a document of 10 pages shows within a second.
- No document from outside can stop the application or read its files.

## Assumptions and dependencies

- The application brings the files of LaTeX and the fonts, or loads them when they are asked for.
- PNG and JPEG are decoded by the application.
- Programs such as Biber or MakeIndex are not part of LaTeX's engine; their results are read as files.

## Decisions and alternatives

- **The original files of LaTeX run.** The alternative is to rebuild classes and packages in Rust. Ferritex did that, and gave 8 of
  361 papers right; each package would be work of its own.
- **Written in Rust, not wrapped.** Tectonic wraps the C code of XeTeX, with several C libraries, and does not run in a browser without
  much work. An engine of our own runs wherever the library does, forbids unsafe code, and has limits for documents from outside.
- **As pdfTeX, not as XeTeX.** Most packages are written for pdfTeX first, and microtype works best there.
- **A page is a drawing, not a PDF file.** The view draws it at once. A PDF file would have to be written and read again.
- **Lua is left for later.** Signs are Unicode inside, lists can be changed, and all state is in one place, so that it can be added.
- **Masks and mixing are calculated in the view.** Rune has neither, so areas are cut before they are drawn.

## Risks

| Risk | Level | Response |
|---|---|---|
| A package needs a command that is missing | medium | The mistake names it with its line; `left_out` lists what is known |
| A document takes very long | low | `Limits` and `Host::goes_on` |
| LaTeX files and fonts have licenses of their own | medium | The library ships none; the guide says what an application has to hand out with them |

## Open points

None.

## Release and rollback

Additive, behind a feature that is off by default. It is taken back by a release without it.
