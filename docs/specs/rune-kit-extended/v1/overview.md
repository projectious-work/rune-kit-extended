# rune-kit-extended: overview (concept, v1)

Non-normative. The requirements are in `requirements.md`.

## Goal

Rune developers can build analysis, planning and document tools from maintained native components,
without writing a grid model, a chart engine or a Gantt view themselves.

## Why this product

Rune Kit is broad. At revision `834d403` it has a virtualized table with tree rows, an editable grid, a
frame-based media timeline, a node graph, a Markdown renderer and a Mermaid renderer. Its charts are a
line and a bar chart over equal bands with `f32` values. What is missing is the layer above: data
analysis, continuous and temporal scales, calendar-aware planning, and the state models that tie views
together.

## Boundaries

| Concern | Owner |
|---|---|
| Windows, layout, text, drawing, input, accessibility bridge | Rune |
| Basic controls, table, Markdown and Mermaid rendering | Rune Kit |
| Analysis models, chart engine, planning, documents, patterns | this product |
| Brand values, fonts, icons | a theme, for example `rune-theme-projectious` |
| Data, persistence, permissions, undo, network, files | the host |

## Choices made in this concept

| Choice | Reason |
|---|---|
| The host owns data; views only propose changes | One place for permissions and undo; the same view works over any backend |
| No automatic scheduling | A wrong schedule that looks authoritative is worse than none. A critical path the host supplies can still be shown |
| Formula neutralization is on by default | Exports are often opened in spreadsheets; the safe choice costs little and can be turned off |
| Web is second tier | Upstream calls its web target experimental |

## Later, not in this version

Pivot tables; statistical, hierarchical, network and geographic chart families; critical-path
calculation; a Markdown editor. They are ideas in `roadmap.yaml`. Each needs a concept change only where
it goes beyond the six areas or a non-goal.

## Decisions for the owner

| No. | Question | Draft assumes |
|---|---|---|
| C1 | Are the six areas and the non-goals right? | yes |
| C2 | Are macOS, Windows and Linux all tier 1 from the first release? This needs a native host of each to test on, because there is no CI. | yes |
| C3 | Is the web second tier, and is mobile out? | yes |
| C4 | Are 100,000 rows, 100,000 samples and 10,000 tasks the right sizes? | yes |
