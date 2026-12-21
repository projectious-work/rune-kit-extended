# 0004. Own plot engine on Rune's shapes

- **Status:** Accepted
- **Date:** 2026-12-20
- **Deciders:** owner, in the working session of 2026-12-21

## Context

Charts and planning need continuous and temporal scales, hit testing, shared viewports and accessibility.
Rune Kit's `LineChart` and `BarChart` use equal bands and `f32` values, and their scale type is private.

State of the art, checked on 2026-12-20:

| Option | Version | Assessment |
|---|---|---|
| **Own engine on `rune::Shape`** | Rune `834d403` | Full control of interaction, tokens and accessibility; most work |
| Plotters | 0.3.7, September 2024 | Draws static plots through exchangeable backends; interaction, hit regions and semantics would still be ours; no release for over two years |
| egui_plot | 0.39.0, December 2026 | Interactive, but bound to egui's own rendering and input |
| Charming | 0.7.0, December 2026 | Generates ECharts configurations and needs a JavaScript engine, against `RKE-006` |
| Extend Rune Kit's charts upstream | Rune `834d403` | Upstream takes no pull requests; its charts aim at small cases |

A trial on 2026-12-20 compiled an external crate against Rune `834d403` and passed headless tests for what
the engine needs: drawing lines, rectangles and a polyline with `canvas(Shape)`; clipping; painting the
element to pixels; pointer position in the element's own points, with its size; wheel events; role and
name in the accessibility tree; and text measurement through `rune::text::measure`. No hidden item was used.
Speed was not measured; that is roadmap item F-03.

## Decision

Build one engine in `model.plot` for charts and planning, and draw its scenes in `view.render`. Use ideas
from D3 (scales, ticks) and Vega-Lite (marks and encodings), but no code. Keep recommending Rune Kit's
charts for small categorical cases.

## Consequences

- Scales, ticks, reduction and layout need careful tests of their own.
- The same time axis serves charts and Gantt views.
- Roadmap item F-03 tests performance before the engine is specified in detail. If it misses the targets,
  this record is reopened.

## Governance

Fitness function `render-boundary`; the workloads of `RKA-047`.
