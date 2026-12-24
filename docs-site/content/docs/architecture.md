---
title: Architecture
description: "Dependencies, layers, Cargo features, design tokens, state ownership and build settings."
weight: 30
icon: sitemap
---

This page follows the frozen architecture,
[`rune-kit-extended-architecture@v2`](https://github.com/projectious-work/rune-kit-extended/tree/main/docs/specs/rune-kit-extended-architecture/v2),
and its [decision records](https://github.com/projectious-work/rune-kit-extended/tree/main/docs/adrs).
Every module of the crate is in place. The plot engine has a first trial version;
the other modules stay empty until the roadmap item that fills them.

## Dependency direction

```mermaid
flowchart TD
    APP[Your application] --> EXT[rune-kit-extended]
    APP --> TH[Theme, optional]
    TH --> EXT
    TH --> KIT[rune-kit]
    EXT --> KIT
    KIT --> RUNE[rune]
    EXT --> RUNE
```

Arrows mean "depends on". `rune-kit-extended` never depends on a theme. Without a
theme, every component uses neutral values derived from Rune Kit's `Kit`.

All Rune crates come from one pinned revision, currently
[`6e57ad7`](https://github.com/anomalyco/rune/commit/6e57ad774e94b3409cd24ba138678b43e7e9ff5a).
Two revisions in one build would produce incompatible types. The crate re-exports
`rune` and `rune_kit`, so an application can use the same revision.

## One crate, two layers

The library is one crate, released as Git tags, with two layers:

- **Model** (`rune_kit_extended::model::*`): data, validation, scales, layout and
  algorithms. It uses no Rune item, so its tests need no window, GPU or theme.
- **View** (`rune_kit_extended::view::*`): Rune components, design tokens, messages
  and drawing. Only `view::render` talks to Rune's drawing and input functions, so
  a change in Rune stays in one place.

`cargo xtask check` enforces these rules on every change, together with
formatting, Clippy, documentation and tests. Feature specifications can add
rules of their own to it.

## Cargo features

Everything beyond the basics is optional, so an application compiles only what it
uses:

| Feature | Provides |
|---|---|
| `patterns` | forms, property inspector, pagination, command palette, states |
| `workbench` | dashboard and application layouts |
| `data-grid` | the data grid, with copy, paste and delimited text |
| `charts-core` | the plot engine and charts; `charts-financial`, `charts-statistical` and `charts-network` add chart families |
| `planning` | Gantt, roadmap, calendar and resource views |
| `document-view` | the document viewer |
| `diagrams` | diagram and graph views |
| `embeds` | chart and plan blocks inside documents |
| `export` | CSV, TSV and PNG export actions |
| `stories` | the story catalogue for galleries |
| `serde` | serialization of models and view states |

## Design tokens

Rune Kit lets other crates attach typed tokens to its `Kit` through the `KitExt`
trait. Each component group has a token type with a neutral default derived from
the base `Kit`. A theme overrides values with `Kit::with_ext` or `Kit::set_ext`.
The token contract is frozen before the first release, so themes can rely on it.

## The application owns the data

The application stores its data and each view's state, such as selection, sort
order and scroll position. A view reports every completed action as one event. A
change is a proposal with the old and new value: the application applies it,
ignores it, or marks the item as pending, which the view draws in a pending
style. Undo is a matter of keeping the proposals.

## One plot engine

Charts and planning views share one engine for scales, ticks, viewports and hit
testing, drawn with Rune's own shapes. It follows ideas from D3 and Vega-Lite but
uses no code from them. Its trial version draws lines, points, bars, candles and
Gantt bars. Its speed is measured on a named computer before it is built in detail.

## Build settings

Rune is large. These settings keep a cold build of the crate with all features and
its tests at about one minute, and a rebuild after a test change at about two
seconds:

```toml
[profile.dev.package."*"]
debug = false
codegen-units = 16
```

Rune and Rune Kit are used without their default features, and Linux builds link
with the `lld` that comes with the Rust toolchain. The
[README](https://github.com/projectious-work/rune-kit-extended#using-the-crate)
shows the same settings for an application.

## Design principles

1. Reuse Rune and Rune Kit before writing something new.
2. Render natively, without a WebView.
3. Support the keyboard and assistive technology from the start, and never use
   color as the only signal.
4. Measure performance before making claims about it.
5. Keep the library free of hidden file, network or clock access.
