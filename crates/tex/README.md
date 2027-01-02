# rune-kit-extended-tex

A TeX engine in Rust without a window (F-166, stage 1). An application adds this package only if it
wants LaTeX; nothing else depends on it.

- **Works:** TeX and e-TeX: macros, fonts (TFM files), paragraphs, hyphenation, tables, formulas and
  pages. Plain TeX runs unchanged. The original files of LaTeX load too, if a host gives each byte
  as a sign of its own (stage 2, in work). The pages are worked out, but not drawn yet.
- **Missing:** `\dump` and loading of formats, most commands of pdfTeX, a meaning for `\special`,
  writing from right to left (`\TeXXeTstate`), `\lastlinefit`, `\savinghyphcodes`, `\showgroups`, `\showifs`, and
  the tracing of commands, macros and paragraphs.
- **Differs by design:** the input is read as UTF-8, so the log shows signs beyond ASCII as they are.
  Formulas may lie 60 deep in each other.
- **Kept open for Lua:** Unicode throughout, and the whole state of a run in one value (`Machine`).

`tests/original.rs` compares it with what pdfTeX wrote for the same documents. To see a log yourself:

```sh
cargo run -p rune-kit-extended-tex --example tex_log crates/tex/tests/cases/macros.tex
```

The fonts in `tests/cases` are for the tests alone: the original files of
Computer Modern by Donald Knuth, which may be copied unchanged, and `ligtest`, which is our own.

It is written new in Rust after the algorithms that Donald Knuth published as `tex.web` and after the
manuals of e-TeX, and checked by trying out the original. No source of pdfTeX or dvipdfmx (both GPL)
may be used here.
