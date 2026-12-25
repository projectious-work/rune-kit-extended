# v0.1.0: Data grids, charts and plans for Rune

> The first release: data grids, charts, planning views, forms, dashboard layouts and a document viewer.


v0.1.0 is the first release. It is for developers who build data-intensive
applications with Rune. It is built for Rune `6e57ad774e94` and needs Rust 1.99.1.

## Highlights

- A data grid with sorting, filters, groups, editing with undo, and remote data
  read in blocks.
- Native charts, from line charts to candles and Pareto charts, and an editable
  Gantt view. On the
  [reference desktop](https://github.com/projectious-work/rune-kit-extended/blob/v0.1.0/docs/performance.md)
  they draw at 60 frames per second.
- One set of design tokens that a theme overrides without a fork.

## Known issues

- Spacing, typography and layout of the default look need work. That is planned
  for v0.2.0.
- In the project example of the gallery, a panel was reported not to move with
  its handle in a browser. The cause is not known yet.
- The headless tests passed on Linux and on macOS (Apple silicon). For Windows and
  Intel Macs the crate was only compiled from Linux.
- Interfaces can still change before version 1.0.

## Install

Follow [Getting started](../docs/getting-started.md). The
[GitHub release](https://github.com/projectious-work/rune-kit-extended/releases/tag/v0.1.0)
has the software bill of materials, and the
[changelog](https://github.com/projectious-work/rune-kit-extended/blob/v0.1.0/CHANGELOG.md)
lists every change.


---
Source: https://projectious-work.github.io/rune-kit-extended/changelog/release-v0-1-0/index.md
