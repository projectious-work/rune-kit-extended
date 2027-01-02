---
title: "v1.0.0: A stable interface, and many more views"
description: "From this version on, updates keep your application working. New: a free canvas, editors, maps, calendars, drawings and notation."
date: 2027-01-02T00:00:00Z
author: projectious.work
tags: [release]
---

v1.0.0 is for developers who build data-intensive applications with Rune. From this version on, later
1.x versions keep your application compiling and its stored data readable. It is built for the same Rune as
v0.2.1 and v0.2.2, `6e57ad774e94`, and needs Rust 1.99.1.

## Highlights

- **A stable interface.** [Stability](../docs/stability.md) says what it covers and which two rules your code follows.
- **A free canvas** for shapes, notes, boards and mind maps, also for several people at once.
- **Editors:** a Markdown and a block editor, comments, and work on one document by several people.
- **Charts:** stacked and special kinds, every flat kind of a spreadsheet, functions, offline maps and a chart builder.
- **Planning:** critical path, deadlines and constraints, calendars by the hour, bookings and portfolios.
- **Drawings and notation:** circuits, automata and geometry as in textbooks, formulas in TeX, chemistry, biology and chess.
- **Applications:** docking, ribbon, notifications, guided tours, an AI conversation, a log view and a frame for phones.
- **Changes in place.** Users edit plans, graphs, charts and drawings by dragging, by keys or as text, and can select and copy
  every text. All texts of the library exist in German too.

Try each one in the [gallery](../gallery.md#all-pages).

## Before you update

Most applications change a few lines. [Upgrade from v0.2](../docs/upgrade-from-v0-2-1.md) has the steps, all changed types and the way
back.

- Many enums can grow now, so a `match` over them needs a last arm. The compiler names every place.
- Some structs have new fields. Fill the rest from the `default`, `new` or `derive` that the guide names.
- Headings are larger, and panels have more room. The guide says
  [what behaves differently](../docs/upgrade-from-v0-2-1.md#what-behaves-differently).
- An older version cannot read table arrangements that v1.0.0 stored. Keep a copy before you update.

## Known issues

- For Windows and Intel Macs the crate is only checked from Linux, not tested.
- The layouts for phones were not tried on a real phone, so iOS and Android are not supported yet.
- The packages in [`crates/`](../docs/stability.md#packages-of-their-own) for simulation, scenes, SQLite and HTTP are not stable yet.
- In a browser without WebGPU the gallery draws on the processor, which is slower.
- Files for Microsoft Project were not tried with that program itself.

## Install

Follow [Getting started](../docs/getting-started.md). The
[GitHub release](https://github.com/projectious-work/rune-kit-extended/releases/tag/v1.0.0)
has a software bill of materials for each package, a record of the build and the tests, and checksums;
[Check a release](../docs/check-a-release.md) explains them. The
[changelog](https://github.com/projectious-work/rune-kit-extended/blob/v1.0.0/CHANGELOG.md)
lists every change.
