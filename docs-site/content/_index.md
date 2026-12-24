---
title: rune-kit-extended
eyebrow: "Rust library · not released yet"
tagline: "Higher-level, brand-independent UI components and data visualization for Rune, the native Rust UI framework."
cta:
  - label: Getting started
    href: /docs/getting-started/
  - label: View on GitHub
    href: https://github.com/projectious-work/rune-kit-extended
    variant: secondary
---

{{< callout type="warning" title="Not released yet" >}}
The first components are built and tested, but there is no release, and interfaces
can still change. The
[capability matrix](https://github.com/projectious-work/rune-kit-extended/blob/main/docs/capability-matrix.md)
says what is complete, partial or planned.
{{< /callout >}}

## Capabilities

{{< cards >}}
{{< card title="Data grid" subtitle="Filter, sort, group and facet models on top of Rune's virtualized table and editable grid." link="/docs/scope/#capability-areas" icon="table" >}}
{{< card title="Charts" subtitle="One native engine for scales, axes, marks and interaction, from sparklines to candlesticks." link="/docs/scope/#capability-areas" icon="chart-line" >}}
{{< card title="Planning" subtitle="Gantt, roadmap, calendar and resource views with calendar-aware time." link="/docs/scope/#capability-areas" icon="calendar" >}}
{{< card title="Documents" subtitle="A document viewer, diagrams and typed chart embeds, built on Rune's Markdown renderer." link="/docs/scope/#capability-areas" icon="file-text" >}}
{{< card title="UI patterns and forms" subtitle="Validated forms, property inspector, pagination and a command palette." link="/docs/scope/#capability-areas" icon="forms" >}}
{{< card title="Any theme" subtitle="Typed design tokens with neutral defaults. A theme overrides them without a fork." link="/docs/architecture/#design-tokens" icon="palette" >}}
{{< /cards >}}

## Built on Rune Kit, not instead of it

Rune Kit already covers many components. This library will compose and extend
them, and add new ones only where a gap is confirmed. It will render natively,
with no mandatory WebView or JavaScript runtime.
