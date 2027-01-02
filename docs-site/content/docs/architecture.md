---
title: Architecture
description: "Dependencies, layers, Cargo features, design tokens, state ownership and build settings."
weight: 30
icon: sitemap
---

This page follows the frozen architecture,
[`rune-kit-extended-architecture@v9`](https://github.com/projectious-work/rune-kit-extended/tree/main/docs/specs/rune-kit-extended-architecture/v9),
and its [decision records](https://github.com/projectious-work/rune-kit-extended/tree/main/docs/adrs).

## Dependency direction

```mermaid
flowchart TD
    APP[Your application] --> EXT[rune-kit-extended]
    EXT -. feature theme-projectious .-> TH[rune-theme-projectious]
    TH --> KIT[rune-kit]
    EXT --> KIT
    KIT --> RUNE[rune]
    EXT --> RUNE
```

Arrows mean "depends on". Only the feature `theme-projectious` brings in a theme's
package; that package never depends on `rune-kit-extended`. Without a theme, every
component uses neutral values derived from Rune Kit's `Kit`. See [Themes](themes.md).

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

Four packages in `crates/` build on it: adapters for SQLite and HTTP, simulation, and scenes. The
library does not depend on them.

`cargo xtask check` enforces these rules on every change, together with
formatting, Clippy, documentation and tests. Feature specifications can add
rules of their own to it.

## Cargo features

Everything beyond the basics is optional, so an application compiles only what it
uses. Each component, chart and drawing [has a feature](choose-parts.md), and each area turns on all its parts.
The [reference](reference.md#cargo-features) lists the areas.

## Design tokens

Rune Kit lets other crates attach typed tokens to its `Kit` through the `KitExt`
trait. Each component group has a token type with a neutral default derived from
the base `Kit`. A theme overrides values with `Kit::with_ext` or `Kit::set_ext`.
The [token contract](https://github.com/projectious-work/rune-kit-extended/blob/main/docs/token-contract.md)
lists every token, so that themes can rely on it.

## The application owns the data

The application stores its data and each view's state, such as selection, sort
order and scroll position. A view reports every completed action as one event. A
change is a proposal with the old and new value: the application applies it,
ignores it, or marks the item as pending, which the view draws in a pending
style. Undo is a matter of keeping the proposals.

## One plot engine

Charts and planning views share one engine for scales, ticks, viewports and hit
testing, drawn with Rune's own shapes. It follows ideas from D3 and Vega-Lite but
uses no code from them. It draws everything from lines, bars and candles to contours and Gantt bars.
Its [speed is measured](https://github.com/projectious-work/rune-kit-extended/blob/main/docs/performance.md)
on a named computer.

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
