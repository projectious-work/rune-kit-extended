---
title: rune-kit-extended
eyebrow: "Rust library · v0.2.1"
tagline: "Higher-level, brand-independent UI components and data visualization for Rune, the native Rust UI framework."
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

{{< callout type="warning" title="Early release" >}}
Version 0.2.1 is an early release, and interfaces can still change. The
[capability matrix](https://github.com/projectious-work/rune-kit-extended/blob/main/docs/capability-matrix.md)
says what is complete, partial or planned.
{{< /callout >}}

## Capabilities

{{< cards >}}
{{< card title="Data grid" subtitle="Filter, sort, group and pivot on top of Rune's virtualized table and editable grid." link="/docs/scope/#capability-areas" icon="table" >}}
{{< card title="Charts" subtitle="One native engine for scales, axes, marks and interaction, from sparklines to candlesticks and Sankey diagrams." link="/docs/scope/#capability-areas" icon="chart-line" >}}
{{< card title="Planning" subtitle="Gantt, roadmap, calendar, resource and capacity views with calendar-aware time." link="/docs/scope/#capability-areas" icon="calendar" >}}
{{< card title="Documents" subtitle="A document viewer with typed chart and plan blocks, and views for Mermaid diagrams and graphs." link="/docs/scope/#capability-areas" icon="file-text" >}}
{{< card title="UI patterns and forms" subtitle="Validated forms, property inspector, a Kanban board, version history and a command palette." link="/docs/scope/#capability-areas" icon="forms" >}}
{{< card title="Any theme" subtitle="Typed design tokens with neutral defaults. A theme overrides them without a fork." link="/docs/architecture/#design-tokens" icon="palette" >}}
{{< /cards >}}

The [gallery](gallery.md) shows them in your browser, without installing anything.

## Built on Rune Kit, not instead of it

Rune Kit already covers many components. This library composes and extends
them, and adds new ones only where a gap is confirmed. It renders natively,
with no mandatory WebView or JavaScript runtime.
