# v0.2.2: Fixes for documents and charts with texts of others

> Documents that could stop the window are refused, and very long names in charts are shortened.


v0.2.2 is for applications that use v0.2.1 and show documents or names from others. Nothing
else changes: the interface is the same, and so are the Rune revision, `6e57ad774e94`, and
Rust 1.99.1. We recommend the update if your application shows texts that others wrote.

## Fixed

- A document with tens of thousands of formulas among as many links or paragraphs can no
  longer stop the window for a while. It is refused with the limit `paragraph_effort`, as
  other documents that are too much work. The same holds for documents with very many
  carriage returns.
- Documents whose lines end with a carriage return alone, as in old files, are read like
  all others.
- Charts show only the beginning of a very long name, and so do the column titles of the
  data grid. The data and the names for assistive technology stay whole.

## Update

Change the tag in `Cargo.toml` to `v0.2.2`. The
[GitHub release](https://github.com/projectious-work/rune-kit-extended/releases/tag/v0.2.2)
has the software bill of materials, and the
[changelog](https://github.com/projectious-work/rune-kit-extended/blob/v0.2.2/CHANGELOG.md)
lists every change. The known issues of [v0.2.1](release-v0-2-1.md) still apply; new
features come with the next version.


---
Source: https://projectious-work.github.io/rune-kit-extended/changelog/release-v0-2-2/index.md
