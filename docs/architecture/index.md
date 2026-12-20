# Architecture

> Dependency direction, design tokens, features and design principles.


This page describes the intended design. It will be updated when the first code
confirms or changes it.

## Dependency direction

```mermaid
flowchart TD
    APP[Your application] --> EXT[rune-kit-extended]
    APP --> TH[Theme]
    TH --> EXT
    TH --> KIT[rune-kit]
    EXT --> KIT
    EXT --> HEAD[rune-headless]
    KIT --> HEAD
    KIT --> RUNE[rune]
    HEAD --> RUNE
```

Arrows mean "depends on". `rune-kit-extended` never depends on a theme. You can
use it with neutral defaults, with your own theme, or with
[rune-theme-projectious](https://github.com/projectious-work/rune-theme-projectious).

All Rune crates must come from one revision. Two revisions in one build produce
incompatible types.

## Design tokens

Rune Kit lets other crates attach typed tokens to its `Kit` through the `KitExt`
trait. This library will use that mechanism:

- **Schema:** the library defines the tokens a component needs, such as the color
  of a chart's grid lines.
- **Default:** the library derives a neutral value from the base `Kit`, so
  components work without a special theme.
- **Override:** a theme sets its own value with `Kit::with_ext` or `Kit::set_ext`.

The sketch below shows the idea. The type does not exist yet:

```rust
use rune::Color;
use rune_kit::{Kit, KitExt};

#[derive(Clone, Debug)]
pub struct ChartTokens {
    pub grid: Color,
    pub axis_text: Color,
}

impl KitExt for ChartTokens {
    fn derive(kit: &Kit) -> Self {
        Self {
            grid: kit.c.border_weak,
            axis_text: kit.c.text_weak,
        }
    }
}
```

## Cargo features

Large subsystems will be optional. An application that only needs pagination
should not have to compile a chart engine. Feature names are not decided yet.

## State ownership

Components will report changes as typed events. The application will own its data,
persistence and undo history. Data models will work and be testable without a
window.

## Design principles

1. Reuse Rune, Rune Headless and Rune Kit before writing something new.
2. Render natively.
3. Support the keyboard and assistive technology from the start, and never use
   color as the only signal.
4. Measure performance before making claims about it.
5. Keep the library free of hidden network access.

## Upstream baseline

Planning is based on Rune commit
[`834d403`](https://github.com/anomalyco/rune/commit/834d403ecb1afe59c8ede55881e1de23bc844483)
of 20 December 2026. Rune is at version 0.0.1 and changes quickly. The project
will pin one tested revision when code is added.


---
Source: https://projectious-work.github.io/rune-kit-extended/docs/architecture/index.md
