---
title: rune-kit-extended
eyebrow: "Rust library · v1.0.0"
tagline: "Native UI components for data-intensive applications in Rust: data grids, charts, planning, documents and diagrams, built on the Rune UI framework."
cta:
  - label: Getting started
    href: /docs/getting-started/
  - label: Try the gallery
    href: /gallery/
    variant: secondary
  - label: View on GitHub
    href: https://github.com/projectious-work/rune-kit-extended
    variant: secondary
---

{{< callout type="info" title="Stable since version 1.0.0" >}}
Your application keeps compiling with every later 1.x version. [Stability](docs/stability.md) says what
that covers, and [Upgrade from v0.2](docs/upgrade-from-v0-2-1.md) what to change once. The
[capability matrix](https://github.com/projectious-work/rune-kit-extended/blob/main/docs/capability-matrix.md)
says what is complete, partial or planned.
{{< /callout >}}

## Capabilities

{{< cards >}}
{{< card title="Tables" subtitle="Filter, group, edit and pivot on top of Rune's virtualized table." link="/docs/scope/#capability-areas" icon="table" >}}
{{< card title="Charts and maps" subtitle="One native engine from sparklines to Smith charts, a chart builder and offline maps." link="/docs/scope/#capability-areas" icon="chart-line" >}}
{{< card title="Planning" subtitle="Gantt, board, calendar, bookings, capacity and portfolio." link="/docs/scope/#capability-areas" icon="calendar" >}}
{{< card title="Documents and editors" subtitle="A viewer, a Markdown and a block editor, comments and work in a team." link="/docs/scope/#capability-areas" icon="file-text" >}}
{{< card title="Free canvas" subtitle="Shapes, notes, boards and mind maps on a ground without edges." link="/docs/scope/#capability-areas" icon="artboard" >}}
{{< card title="Graphs and drawings" subtitle="Networks that arrange themselves, Mermaid, circuits and geometry." link="/docs/scope/#capability-areas" icon="sitemap" >}}
{{< card title="Notation" subtitle="Formulas in TeX, chemistry, biology, algorithms and chess." link="/docs/scope/#capability-areas" icon="math-function" >}}
{{< card title="Forms and frame" subtitle="Validated forms, docking, ribbon, notifications and a frame for phones." link="/docs/scope/#capability-areas" icon="forms" >}}
{{< card title="Any theme" subtitle="75 color themes, or your own through design tokens, without a fork." link="/docs/color-themes/" icon="palette" >}}
{{< /cards >}}

## See it running

![The Analytics page of the gallery: a table of orders beside two charts](/images/gallery-analytics.webp "Analytics: a filter in the table reaches both charts")

[Open the gallery](gallery.md) in your browser, without installing anything. It has
[a page for each component](gallery.md#all-pages).

## Built on Rune Kit, not instead of it

Rune Kit already covers many components. This library composes and extends
them, and adds new ones only where a gap is confirmed. It renders natively,
with no mandatory WebView or JavaScript runtime.
