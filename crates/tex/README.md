# rune-kit-extended-tex

A TeX engine in Rust without a window (F-166, stage 1). An application adds this package only if it
wants LaTeX; nothing else depends on it.

- **Works:** tokens, macros, conditions, registers, groups, the expressions and expansion commands of
  e-TeX, `\read`, `\write` and `\input`.
- **Missing:** fonts, boxes, paragraphs, formulas, tables, pages. Letters are read and dropped.
- **Kept open for Lua:** Unicode throughout, and the whole state of a run in one value (`Machine`).

`tests/original.rs` compares it with what pdfTeX wrote for the same documents. To see a log yourself:

```sh
cargo run -p rune-kit-extended-tex --example tex_log crates/tex/tests/cases/macros.tex
```

It is written new in Rust after the algorithms that Donald Knuth published as `tex.web` and after the
manuals of e-TeX, and checked by trying out the original. No source of pdfTeX or dvipdfmx (both GPL)
may be used here.
