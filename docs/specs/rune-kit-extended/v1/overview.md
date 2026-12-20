# rune-kit-extended: overview (concept, v1)

Non-normative. The requirements are in `requirements.md`. This version follows the repository
briefing of 2026-12-20, which replaced the earlier combined briefing for library and theme.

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
| Brand values, fonts, icons, branded gallery and visual checks | a theme, for example `rune-theme-projectious` |
| Token contract, compatibility record, story catalogue | this product, for themes to consume |
| Data, persistence, permissions, undo, network, files | the host |

## Choices made in this concept

| Choice | Reason |
|---|---|
| The host owns data; views only propose changes | One place for permissions and undo; the same view works over any backend |
| No automatic scheduling | A wrong schedule that looks authoritative is worse than none. A critical path the host supplies can still be shown |
| Formula neutralization is on by default | Exports are often opened in spreadsheets; the safe choice costs little and can be turned off |
| Desktop browsers are supported; mobile is investigated | The owner's decision. Upstream calls its web target experimental, so web support is a risk that a trial in E0 checks first |
| Supported means: builds for the target and headless tests pass | No hosted CI and no native host of every platform; native checks are recorded where a machine is available |
| Stories are published as a catalogue | A theme renders them with its own `Kit` without this product depending on the theme |

## Later, not in this version

Pivot tables; spreadsheet-like entry; hierarchical, network, multidimensional, scientific and
geographic chart families; capacity analysis; critical-path calculation; portfolio views. They are ideas
in `roadmap.yaml`. Each needs a concept change only where it goes beyond the seven areas or a non-goal.

## Decisions for the owner

Answered by the owner on 2026-12-20.

| No. | Question | Decision |
|---|---|---|
| C1 | Are the seven areas and the non-goals right? | yes |
| C2 | Which platforms are supported, and what does supported require? | macOS, Windows, Linux and desktop browsers; builds for the target and headless tests pass |
| C3 | Is mobile in scope? | investigated, no support claimed |
| C4 | Are 100,000 rows, 100,000 samples and 10,000 tasks the right sizes? | yes |
