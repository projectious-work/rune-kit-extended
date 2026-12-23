# Token contract

The design tokens of rune-kit-extended (`token-contract-and-stories`). Every component takes its colors and
sizes from these groups and from Rune's `Kit`. A theme that sets nothing gets the neutral derivation.

```rust
let kit = kit.with_ext(GridTokens { focus: my_color, ..GridTokens::derive(&kit) });
```

`c` is `Kit::c`, the palette of the `Kit`. Contrast is WCAG 2.2 contrast against `c.bg_base` or the named
field; the neutral light and dark values meet it, and a theme has to meet it with its own values.

## PatternTokens

Feature `patterns`.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `section_label` | Label of a group of rows in an inspector or form | `Color` | — | `c.text_muted` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `step_done` | Sign of a finished step | `Color` | — | `c.success.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `step_current` | Sign of the current step | `Color` | — | `c.icon_accent` | light and dark; needs 3:1 | the neutral derivation applies |
| `step_upcoming` | Sign of a step not reached yet | `Color` | — | `c.icon_muted` | light and dark; needs 3:1 | the neutral derivation applies |
| `step_error` | Sign of a step with an error | `Color` | — | `c.danger.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `empty_icon` | Icon of an empty state | `Color` | — | `c.icon_muted` | light and dark; needs 3:1 | the neutral derivation applies |
| `error_icon` | Icon of an error state | `Color` | — | `c.danger.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `label_width` | Width of the label column of an inspector, in points | `f32` | points | `160.0` | light and dark alike | the neutral derivation applies |

## GridTokens

Feature `data-grid`.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `header_bg` | Header row | `Color` | — | `c.layer_01` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `header_text` | Column titles | `Color` | — | `c.text_muted` | light and dark; needs 4.5:1 on `header_bg` | the neutral derivation applies |
| `line` | Lines between rows and columns | `Color` | — | `c.border_muted` | light and dark; none needed: it carries no information alone | the neutral derivation applies |
| `stripe` | Every second row, where stripes are on | `Color` | — | `c.layer_01` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `row_hover` | Row under the pointer | `Color` | — | `c.hover` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `selection` | Selected rows and cells | `Color` | — | `c.bg_accent with alpha 0.16` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `focus` | Ring of the focused cell and of the cell being edited | `Color` | — | `c.border_focus` | light and dark; needs 3:1 | the neutral derivation applies |
| `pending` | Sign of a change the host has not decided yet | `Color` | — | `c.warning.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `error` | Sign of a value that was refused | `Color` | — | `c.danger.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `pinned_edge` | Edge between pinned and scrolling columns | `Color` | — | `c.icon_faint` | light and dark; needs 3:1 | the neutral derivation applies |
| `total_bg` | Total rows | `Color` | — | `c.layer_02` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `total_text` | Values of total rows | `Color` | — | `c.text_base` | light and dark; needs 4.5:1 on `total_bg` | the neutral derivation applies |
| `row_height` | Height of a row, in points | `f32` | points | `28.0` | light and dark alike | the neutral derivation applies |

## ChartTokens

Feature `charts-core`; also compiled with `planning`, for the plot surface.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `background` | Plot area | `Color` | — | `c.bg_base` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `axis` | Axis lines | `Color` | — | `c.icon_faint` | light and dark; needs 3:1 | the neutral derivation applies |
| `grid_line` | Grid lines | `Color` | — | `c.border_muted` | light and dark; none needed: it carries no information alone | the neutral derivation applies |
| `label` | Axis and legend text | `Color` | — | `c.text_muted` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `series` | Series in order, repeated after the fifth; shape or pattern tells series apart as well (RKA-040) | `[Color; 5]` | — | `c.text_accent, c.warning.icon, c.success.icon, c.danger.icon, c.info.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `sequential_low` | Lowest value of a sequential ramp | `Color` | — | `c.layer_03` | light and dark; none needed: it carries no information alone | the neutral derivation applies |
| `sequential_high` | Highest value of a sequential ramp | `Color` | — | `c.bg_accent` | light and dark; needs 3:1 | the neutral derivation applies |
| `diverging_low` | Lowest value of a diverging ramp | `Color` | — | `c.danger.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `diverging_middle` | Middle of a diverging ramp | `Color` | — | `c.layer_03` | light and dark; none needed: it carries no information alone | the neutral derivation applies |
| `diverging_high` | Highest value of a diverging ramp | `Color` | — | `c.info.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `gain` | Rising value | `Color` | — | `c.success.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `loss` | Falling value | `Color` | — | `c.danger.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `missing` | Sign of missing data | `Color` | — | `c.icon_faint` | light and dark; needs 3:1 | the neutral derivation applies |
| `crosshair` | Crosshair | `Color` | — | `c.icon_muted` | light and dark; needs 3:1 | the neutral derivation applies |
| `selection` | Selected or hovered item | `Color` | — | `c.border_focus` | light and dark; needs 3:1 | the neutral derivation applies |
| `annotation` | Notes and reference lines | `Color` | — | `c.warning.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `line_width` | Width of a series line, in points | `f32` | points | `1.5` | light and dark alike | the neutral derivation applies |
| `marker_size` | Width of a marker, in points | `f32` | points | `6.0` | light and dark alike | the neutral derivation applies |

## PlanningTokens

Feature `planning`; also compiled with `charts-core`, for the plot surface.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `working` | Working time | `Color` | — | `c.bg_base` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `non_working` | Non-working time | `Color` | — | `c.layer_01` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `label` | Task names and dates | `Color` | — | `c.text_base` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `task` | Task bar | `Color` | — | `c.bg_accent` | light and dark; needs 3:1 | the neutral derivation applies |
| `summary` | Summary bar | `Color` | — | `c.icon_base` | light and dark; needs 3:1 | the neutral derivation applies |
| `milestone` | Milestone | `Color` | — | `c.warning.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `baseline` | Planned position before changes | `Color` | — | `c.icon_faint` | light and dark; needs 3:1 | the neutral derivation applies |
| `open` | Part that is still open, drawn on the task bar | `Color` | — | `c.bg_base` | light and dark; needs 3:1 on `task` | the neutral derivation applies |
| `dependency` | Line between tasks | `Color` | — | `c.icon_muted` | light and dark; needs 3:1 | the neutral derivation applies |
| `today` | Line of the current day | `Color` | — | `c.danger.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `conflict` | Sign of a conflict | `Color` | — | `c.danger.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `preview` | Outline of a task being moved | `Color` | — | `c.border_focus` | light and dark; needs 3:1 | the neutral derivation applies |
| `pending` | Sign of a change the host has not decided yet | `Color` | — | `c.warning.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `bar_height` | Height of a task bar, in points | `f32` | points | `16.0` | light and dark alike | the neutral derivation applies |

## DocumentTokens

Feature `document-view`.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `outline_text` | Entries of the outline | `Color` | — | `c.text_muted` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `outline_current` | Entry of the section being read | `Color` | — | `c.text_base` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `outline_marker` | Sign beside that entry | `Color` | — | `c.icon_accent` | light and dark; needs 3:1 | the neutral derivation applies |
| `search_match` | Background of a search match | `Color` | — | `c.warning.bg` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `search_current` | Outline of the current match | `Color` | — | `c.warning.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `embed_frame` | Frame around an embedded chart or plan | `Color` | — | `c.border_base` | light and dark; none needed: it carries no information alone | the neutral derivation applies |
| `embed_error` | Message in place of an embed that was refused | `Color` | — | `c.danger.fg` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `content_width` | Largest width of the text, in points | `f32` | points | `720.0` | light and dark alike | the neutral derivation applies |

## GraphTokens

Feature `diagrams`.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `node_bg` | Node | `Color` | — | `c.layer_01` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `node_border` | Outline of a node | `Color` | — | `c.icon_muted` | light and dark; needs 3:1 | the neutral derivation applies |
| `node_text` | Name of a node | `Color` | — | `c.text_base` | light and dark; needs 4.5:1 on `node_bg` | the neutral derivation applies |
| `edge` | Line between nodes | `Color` | — | `c.icon_muted` | light and dark; needs 3:1 | the neutral derivation applies |
| `edge_label` | Name of an edge | `Color` | — | `c.text_muted` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `group_bg` | Group of nodes | `Color` | — | `c.layer_02` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `highlight` | Selected node or path | `Color` | — | `c.border_focus` | light and dark; needs 3:1 | the neutral derivation applies |
| `error` | Node or edge with an error | `Color` | — | `c.danger.icon` | light and dark; needs 3:1 | the neutral derivation applies |
