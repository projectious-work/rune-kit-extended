# document-blocks: overview (feature, v1)

Basis: `rune-kit-extended-architecture@v3`. Roadmap: F-20. Builds on the features `document-viewer`, `core-charts`
and `gantt-view`.

## Purpose

A Markdown document can contain charts and plans as fenced data blocks. The data is checked completely before
anything is drawn; a block that fails shows the reason and its source, and the rest stays readable.

## Scope

| In | Out |
|---|---|
| `rune-chart`: line, step, area, bar and point charts | Candles, histograms, heat maps in blocks |
| `rune-plan`: tasks, summaries, milestones, dependencies on whole days, read only | Times of day, time zones, resources, editing |
| Block kinds that an application adds | Loading data from a file or address |

## Approach

`model.embed` reads JSON with its own strict, bounded reader: the crate has no JSON parser among its dependencies,
and its manifest is frozen. `view.document` reads the registered blocks when the source is set, keeps their state and
draws the frame. `view.embed` draws charts and plans with `ChartView` and `GanttView`.

## Deviations from the architecture

`RKA-044` is met for the two built-in kinds, `rune-chart` and `rune-plan`. A kind that an application adds may have a
format of its own, without a schema name and version. The application is responsible for checking it: of the limits of
the architecture only `embeds_per_document` applies to it.

## Open questions

| Question | Recommendation |
|---|---|
| Keep the own JSON reader, or allow `serde_json` for `embeds`? | Keep it; it is small, bounded and tested. Revisit only with the next architecture version |
| Should blocks take candles and statistical charts? | Later, as further kinds behind their features; `embeds` does not enable them |
| Should a match of the search inside a block be shown? | Not in v1: the search leaves out the source of blocks |
| Should plans take times and a zone? | Later, as version 2 of the plan schema |
