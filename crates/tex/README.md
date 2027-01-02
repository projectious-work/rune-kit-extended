# rune-kit-extended-tex

A TeX engine in Rust without a window (F-166). It reads the original files of LaTeX and its packages and gives
finished pages as plain data. Applications turn on the feature `latex-engine` of rune-kit-extended to show them; the
package also works alone. The contract is `docs/specs/latex-engine`.

- **Works:** TeX, e-TeX and the commands of pdfTeX that LaTeX packages need: fonts (TFM, virtual, Type 1, and the fonts in
  PDF files), paragraphs with microtype, tables, formulas, colors, TikZ, shadings, transparency, links, bookmarks, and
  PDF files as pictures. Other pictures are handed on as they are; the application decodes them.
- **Missing:** LuaTeX and XeTeX, writing from right to left (`\TeXXeTstate`), fonts that exist only as METAFONT bitmaps,
  `\lastlinefit`, `\savinghyphcodes`, `\showgroups`, `\showifs`, and most traces.
- **Differs by design:** formulas may lie 60 deep in each other, and some limits are lower than those of pdfTeX.

## Running a document

The engine reads no file and no clock. A `Host` answers each name it asks for: macros, `.tfm`, `.pfb`, `.enc`, `.vf`,
`pdftex.map`. It gets names from the document, so answer only from a set of files that you chose, never with any path of the disk.

LaTeX takes long to load, so store its state once and begin each document with it. The state fits only the version of this
package that wrote it. Write this as `latex.tex`:

```tex
\catcode`\{=1 \catcode`\}=2 \catcode`\#=6
\input pdftexconfig.tex
\catcode`\{=12 \catcode`\}=12 \catcode`\#=12
\input latex.ltx
```

Run it with `bytes = true`; `Outcome::format` is the state. Give it as `format` to each document, again with `bytes = true`.
`Outcome::missing` names every file that the host did not have. A document with a table of contents or references needs a second run
with the files that the first one gave to `Host::write`.

## Documents from others

A document is a program. `Limits` ends one that wants too much, and `Host::goes_on` lets you end it from outside. It can need up
to three times `Limits::memory`. Run it on a thread of its own with a stack of 2 MB, or 16 MB in a program that is not
optimized. Nothing in a document can start a program.

## Tests

`tests/original.rs` compares the log with what pdfTeX wrote for the same documents; `tests/hostile.rs` holds damaged and greedy ones.
To see a log yourself:

```sh
cargo run -p rune-kit-extended-tex --example tex_log crates/tex/tests/cases/macros.tex
```

The fonts in `tests/cases` are for the tests alone: the original files of Computer Modern by Donald Knuth, which may be
copied unchanged, and `ligtest`, which is our own.

## Where it comes from

It is written new in Rust after the algorithms that Donald Knuth published as `tex.web`, after the manuals of e-TeX and pdfTeX and
the published descriptions of the font and PDF formats, and checked by trying out the original. No source of pdfTeX, dvipdfmx or
poppler (all GPL) may be used here. The package contains no file of LaTeX; whoever ships such files follows their licenses
(`THIRD_PARTY_NOTICES.md`).
