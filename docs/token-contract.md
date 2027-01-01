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
| `total_bg` | Total rows | `Color` | — | `c.layer_01` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `total_text` | Values of total rows | `Color` | — | `c.text_base` | light and dark; needs 4.5:1 on `total_bg` | the neutral derivation applies |
| `row_height` | Height of a row, in points; at least this on touch | `f32` | points | `size.row` of the design layer: `28.0` at the default density | light and dark alike | the neutral derivation applies |

## GridFormatTokens

Feature `data-grid`.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `scale` | Below the largest value of a color scale; smaller values get less of it | `Color` | — | `c.bg_accent with alpha 0.42` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `scale_below` | Below the smallest value of a scale with a middle | `Color` | — | `c.warning.icon with alpha 0.42` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `bar` | Bar of a value | `Color` | — | `c.bg_accent with alpha 0.3` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `bar_below` | Bar of a value below zero | `Color` | — | `c.danger.icon with alpha 0.3` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `good` | Sign of a value that is as it should be | `Color` | — | `c.success.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `attention` | Sign of a value that is worth a look | `Color` | — | `c.warning.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `bad` | Sign of a value that is wrong | `Color` | — | `c.danger.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `block` | Cells of a selected block | `Color` | — | `c.bg_accent with alpha 0.16` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `block_fill` | Cells that a fill would reach | `Color` | — | `c.bg_accent with alpha 0.08` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |

## ChartTokens

Feature `charts-core`; also compiled with `planning`, for the plot surface.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `background` | Plot area | `Color` | — | `c.bg_base` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `axis` | Axis lines | `Color` | — | `c.text_muted` | light and dark; needs 3:1 | the neutral derivation applies |
| `grid_line` | Grid lines | `Color` | — | `c.border_muted` at half its alpha | light and dark; none needed: it carries no information alone | the neutral derivation applies |
| `label` | Axis and legend text | `Color` | — | `c.text_muted` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `series` | Series in order, repeated after the fifth; shape or pattern tells series apart as well (RKA-040) | `[Color; 5]` | — | `c.text_accent`, then orange, teal, violet and magenta: `d25d35, 33a192, 6244ab, 970e62` in light, `d67529, 18aea2, 894acf, a65570` in dark | light and dark; needs 3:1 | the neutral derivation applies |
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
| `guide_width` | Width of a grid line or another guide, quiet by its color, in points | `f32` | points | `1.0` | light and dark alike | the neutral derivation applies |
| `axis_width` | Width of an axis, its ticks, an arrow and a connection, in points | `f32` | points | `1.25` | light and dark alike | the neutral derivation applies |
| `outline_width` | Width of the outline of a pale area, in points | `f32` | points | `1.5` | light and dark alike | the neutral derivation applies |
| `line_width` | Width of a series line, in points | `f32` | points | `2.25` | light and dark alike | the neutral derivation applies |
| `strong_width` | Width of a line that stands out from the others, in points | `f32` | points | `3.0` | light and dark alike | the neutral derivation applies |
| `marker_size` | Width of a marker, in points | `f32` | points | `7.0` | light and dark alike | the neutral derivation applies |
| `area_share` | How much of its color the area below a line or inside an outline has | `f32` | — | `0.2` | light and dark alike | the neutral derivation applies |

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
| `embed_height` | Height of a drawn chart or plan, in points | `f32` | points | `360.0` | light and dark alike | the neutral derivation applies |
| `content_width` | Largest width of the text, in points | `f32` | points | `720.0` | light and dark alike | the neutral derivation applies |

## CanvasTokens

Feature `canvas`.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `ground` | Ground of a drawing without a color of its own | `Color` | — | `c.bg_base` | light and dark; carries `ink` | the neutral derivation applies |
| `grid` | Points of the grid | `Color` | — | `c.border_base` | light and dark; none needed: it carries no information alone | the neutral derivation applies |
| `ink` | Lines and texts: ink, gray, red, orange, yellow, green, teal, blue, violet | `[Color; 9]` | — | `c.text_base` and eight fixed colors for each appearance | light and dark; needs 4.5:1 to `ground` | the neutral derivation applies |
| `area` | Areas that are filled evenly, in the same order | `[Color; 9]` | — | `ground` with 30 % of the bright colors on a light ground, 20 % of the deep ones on a dark one | light and dark; `ink` of the same color on it needs 4.5:1 | the neutral derivation applies |
| `hatch` | Lines that fill an area, in the same order | `[Color; 9]` | — | `ground` with 55 % of `ink` | light and dark; none needed: the edge of the shape is an `ink` | the neutral derivation applies |
| `chosen` | Frame and handles of what is chosen | `Color` | — | `c.border_focus` | light and dark; needs 3:1 | the neutral derivation applies |
| `guide` | Lines that show why something snapped | `Color` | — | red of `ink` | light and dark; needs 3:1 | the neutral derivation applies |
| `pointer` | Trail of the pointer to show things with | `Color` | — | red of `ink` | light and dark; needs 3:1 | the neutral derivation applies |
| `hand` | Font of texts that look written by hand; the library brings none | `Option<Family>` | — | `None`: the font of the application | light and dark alike | the neutral derivation applies |

## EditorTokens

Feature `editors`.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `source_heading` | Headings in the source of a document | `Color` | — | `c.text_accent` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `source_marker` | Signs of lists, tasks and quotes in the source | `Color` | — | `c.text_accent` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `source_code` | Code in the source | `Color` | — | `c.text_muted` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `divider` | Lines between toolbar, source, preview and the last line | `Color` | — | `c.border_base` | light and dark; none needed: it carries no information alone | the neutral derivation applies |
| `place` | Behind words that a comment refers to | `Color` | — | `c.warning.icon` at 10 % | light and dark; text on it needs 4.5:1 | the neutral derivation applies |
| `place_active` | Behind the words of the comment that is open | `Color` | — | `c.warning.icon` at 19 % | light and dark; text on it needs 4.5:1 | the neutral derivation applies |

## PeopleTokens

Always there.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `people` | Edges, signs and carets of the people who work on something together | `[Color; 8]` | — | eight colors of its own, none of them red | light and dark; needs 4.5:1, also for the letters on it | the neutral derivation applies |
| `selection` | Share of that color behind words that someone else has chosen | `f32` | share | `0.22` | light and dark; text on it needs 4.5:1 | the neutral derivation applies |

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
| `edge_width` | Width of a line between nodes, in points | `f32` | points | `1.25` | light and dark alike | the neutral derivation applies |
| `edge_strong` | Width of a selected line or one with an error, in points | `f32` | points | `2.25` | light and dark alike | the neutral derivation applies |

# The design layer

The groups below make `Design` (`design-layer@v5`), which every feature compiles. It holds what several
components share. `Design::derive(&kit)` gives the neutral values; a theme sets some fields, derives the
rest and calls `apply`:

```rust
let design = Design { shape: my_shape, ..Design::derive(&kit) };
let kit = design.apply(kit);
```

`Design::apply` attaches the layer and sets these fields of the `Kit`, and no other, so that Rune's own
controls match: `c.border_weak` and `elevation.input` from `state.control_edge`; `c.text_muted` from
`state.text_quiet`; `c.border_focus`, `metrics.focus_ring` and `metrics.field` from `state.focus`,
`state.focus_width` and `state.focus_offset`; `radius.sm`, `md`, `lg` and `xl` from `shape`;
`c.scrim` from `scrim.dialog`; `ty.small` and `ty.small_medium` from `text.caption` and `text.overline`.
The edges of radios, checked boxes and neutral buttons (`metrics.radio_look`, `c.std_border`,
`elevation.button_neutral`) come from `state.control_edge` too.

A theme that changes colors only needs no layer of its own: `derive` gives it the neutral distances,
text styles, sizes and density.

`Design::look(kit)` gives any `Kit` the finished look of this library in one call, that of the gallery: the
layer applied, clearer quiet texts, filled checked boxes and quiet dividing lines. For a system that asks for
more contrast, pass `kit.increased_contrast()`:

```rust
let kit = Design::look(Kit::neutral(dark));
```

## ChemistryTokens

Feature `chemistry`.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `ink` | Bonds, arrows and letters | `Color` | — | `c.text_base` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `oxygen` | Letters of oxygen | `Color` | — | a red, moved toward `c.text_base` until it has 4.5:1 | light and dark; needs 4.5:1; the letter says the element, too | the neutral derivation applies |
| `nitrogen` | Letters of nitrogen | `Color` | — | a blue, moved in the same way | as `oxygen` | the neutral derivation applies |
| `sulfur` | Letters of sulfur and selenium | `Color` | — | a dark yellow, moved in the same way | as `oxygen` | the neutral derivation applies |
| `phosphorus` | Letters of phosphorus and boron | `Color` | — | an orange, moved in the same way | as `oxygen` | the neutral derivation applies |
| `halogen` | Letters of fluorine, chlorine, bromine and iodine | `Color` | — | a green, moved in the same way | as `oxygen` | the neutral derivation applies |

## MapTokens

Feature `maps`.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `sea` | Sea and everything that is no region | `Color` | — | `c.bg_base`, opaque | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `land` | Region without a value | `Color` | — | `c.layer_02` over the sea, or `c.layer_03` where that has less than 1.25:1 to the sea | light and dark; 1.25:1 to the sea; none needed for its information: border, legend and table say it, too | the neutral derivation applies |
| `value_low` | Region with the lowest value | `Color` | — | the land with 30 percent of `value_high` | light and dark; none needed: legend, readout and table say the value, too | the neutral derivation applies |
| `value_high` | Region with the highest value | `Color` | — | `ChartTokens::sequential_high` over the sea | light and dark; needs 3:1 | the neutral derivation applies |
| `border` | Line between regions and around circles | `Color` | — | the sea | light and dark; none needed: it carries no information alone | the neutral derivation applies |
| `grid_line` | Meridians and parallels | `Color` | — | `ChartTokens::grid_line` | light and dark; none needed: it carries no information alone | the neutral derivation applies |
| `place` | Circle of a place | `Color` | — | second color of `ChartTokens::series` | light and dark; needs 3:1 | the neutral derivation applies |
| `place_size` | Diameter of the circle with the largest value | `f32` | points | `36.0` | light and dark alike | the neutral derivation applies |
| `link` | Line of a connection | `Color` | — | fourth color of `ChartTokens::series` | light and dark; needs 3:1 | the neutral derivation applies |
| `link_width` | Width of the line with the largest value | `f32` | points | `6.0` | light and dark alike | the neutral derivation applies |

## ChessTokens

Feature `chess`.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `light` | Light square | `Color` | — | white with 14 percent of `c.info.icon` | bright in light and dark; `ink` on it needs 4.5:1 | the neutral derivation applies |
| `dark` | Dark square | `Color` | — | white with 62 to 34 percent of `c.info.icon`, the most that leaves `ink` 4.5:1 | bright in light and dark; `ink` on it needs 4.5:1 | the neutral derivation applies |
| `print` | Ground of a printed board, and the lines that fill its dark squares | `[Color; 2]` | — | `paper`, and `paper` with 60 percent of `ink` | light and dark alike | the neutral derivation applies |
| `paper` | White pieces, and the lines in black ones | `Color` | — | white | light and dark alike | the neutral derivation applies |
| `ink` | Black pieces, outlines, and the edge of a printed board | `Color` | — | `c.black`, opaque | light and dark alike | the neutral derivation applies |
| `last` | Squares of the last move | `Color` | — | `c.warning.icon` with 45 percent | light and dark; none needed: the moves say it, too | the neutral derivation applies |
| `chosen` | Chosen piece and the squares that it can go to | `Color` | — | `c.success.icon`, with ink until it has 3:1 | light and dark; needs 3:1 to `light`; frame, dot and ring tell it by form | the neutral derivation applies |
| `check` | Frame around a king that is attacked | `Color` | — | `c.danger.icon`, with ink until it has 3:1 | light and dark; needs 3:1 to `light`; the line below the board says it, too | the neutral derivation applies |
| `marks` | Green, red, yellow and blue marks of the author | `[Color; 4]` | — | `c.success.icon`, `c.danger.icon`, `c.warning.icon`, `c.info.icon`, each with ink until it has 3:1 | light and dark; needs 3:1 to `light` | the neutral derivation applies |
| `shown` | Ground of the shown move in the text | `Color` | — | the card with 5 to 50 percent of `c.info.icon`, or of white or black away from the text: the first with 1.35:1 to the card, else the one with most, where the text keeps 4.5:1 | light and dark; `c.text_base` on it needs 4.5:1; the move is underlined, too | the neutral derivation applies |

## Design

The layer itself.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `space` | Distances by step and by purpose | `Space` | — | see `Space` | light and dark alike | the neutral derivation applies |
| `text` | Text styles and their families | `TextRoles` | — | see `TextRoles` | light and dark | the neutral derivation applies |
| `shape` | Corners and line widths | `ShapeRoles` | — | see `ShapeRoles` | light and dark alike | the neutral derivation applies |
| `level` | The levels page, card, floating and dialog | `[Level; 4]` | — | see `Level` | light and dark | the neutral derivation applies |
| `size` | Sizes of rows, targets and pages | `Size` | — | see `Size` | light and dark alike | the neutral derivation applies |
| `breakpoint` | Widths at which a layout changes | `Breakpoint` | — | see `Breakpoint` | light and dark alike | the neutral derivation applies |
| `motion` | Durations and curves | `MotionRoles` | — | see `MotionRoles` | light and dark alike | the neutral derivation applies |
| `state` | Colors and widths of control states | `StateRoles` | — | see `StateRoles` | light and dark | the neutral derivation applies |
| `scrim` | Covers behind overlays | `Scrim` | — | see `Scrim` | light and dark | the neutral derivation applies |
| `icon` | Icon sizes | `IconRoles` | — | see `IconRoles` | light and dark alike | the neutral derivation applies |
| `density` | How tight the distances are; change it with `Design::with_density` | `Density` | — | `Regular` | light and dark alike | the neutral derivation applies |

## Space

Distances as at the density `Regular`. `Design::spacing` gives them with the purposes scaled by the density (0.75, 1.0 or 1.25, to whole points, never below 1); components use those.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `s1` | Step 1 of the scale, for hosts | `f32` | points | `4.0` | light and dark alike | the neutral derivation applies |
| `s2` | Step 2 of the scale, for hosts | `f32` | points | `8.0` | light and dark alike | the neutral derivation applies |
| `s3` | Step 3 of the scale, for hosts | `f32` | points | `12.0` | light and dark alike | the neutral derivation applies |
| `s4` | Step 4 of the scale, for hosts | `f32` | points | `16.0` | light and dark alike | the neutral derivation applies |
| `s5` | Step 5 of the scale, for hosts | `f32` | points | `24.0` | light and dark alike | the neutral derivation applies |
| `s6` | Step 6 of the scale, for hosts | `f32` | points | `32.0` | light and dark alike | the neutral derivation applies |
| `s7` | Step 7 of the scale, for hosts | `f32` | points | `48.0` | light and dark alike | the neutral derivation applies |
| `s8` | Step 8 of the scale, for hosts | `f32` | points | `64.0` | light and dark alike | the neutral derivation applies |
| `s9` | Step 9 of the scale, for hosts | `f32` | points | `96.0` | light and dark alike | the neutral derivation applies |
| `hairline` | Between a sign and what it marks | `f32` | points | `2.0` | light and dark alike | the neutral derivation applies |
| `control` | Between the parts of one control, a field and its help, a heading and its group | `f32` | points | `s1` | light and dark alike | the neutral derivation applies |
| `related` | Between separate controls, beside and below each other | `f32` | points | `s2` | light and dark alike | the neutral derivation applies |
| `group` | Between groups of controls with a topic of their own | `f32` | points | `s4` | light and dark alike | the neutral derivation applies |
| `section` | Between sections, and around an empty state | `f32` | points | `s5` | light and dark alike | the neutral derivation applies |
| `panel` | Inside a panel or notice | `f32` | points | `s4` | light and dark alike | the neutral derivation applies |
| `page` | Inside a page | `f32` | points | `s5` | light and dark alike | the neutral derivation applies |

## TextRoles

The text styles. `TextRoles::style` gives Rune's style of one, with the family of its purpose.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `display` | The largest title | `TypeStyle` | — | 40 points, weight 700, heading family; all headings grow with `ty.ui_medium` | light and dark | the neutral derivation applies |
| `h1` | Heading of level 1 | `TypeStyle` | — | 32 points, weight 700 | light and dark | the neutral derivation applies |
| `h2` | Heading of level 2 | `TypeStyle` | — | 26 points, weight 600 | light and dark | the neutral derivation applies |
| `h3` | Heading of level 3 | `TypeStyle` | — | 22 points, weight 600 | light and dark | the neutral derivation applies |
| `h4` | Heading of level 4 | `TypeStyle` | — | 18 points, weight 600 | light and dark | the neutral derivation applies |
| `h5` | Heading of level 5, such as the title of a chart | `TypeStyle` | — | 15 points, weight 600 | light and dark | the neutral derivation applies |
| `body_large` | Large running text | `TypeStyle` | — | `ty.ui` plus 2 points, body family | light and dark | the neutral derivation applies |
| `body` | Running text | `TypeStyle` | — | `ty.ui` | light and dark | the neutral derivation applies |
| `caption` | Captions and small labels | `TypeStyle` | — | `ty.small`, at least 12 points on lines of 16 | light and dark | the neutral derivation applies |
| `overline` | A short line above a heading | `TypeStyle` | — | `ty.small_medium`, at least 12 points on lines of 16 | light and dark | the neutral derivation applies |
| `code` | Code | `TypeStyle` | — | `ty.mono`, code family | light and dark | the neutral derivation applies |
| `families` | The family of each purpose | `Families` | — | see `Families` | light and dark alike | the neutral derivation applies |

## TypeStyle

One text style.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `size` | Size of the text | `f32` | points | of the `Kit` style | light and dark alike | the neutral derivation applies |
| `weight` | Weight | `f32` | CSS weight | of the `Kit` style | light and dark alike | the neutral derivation applies |
| `line_height` | Height of a line; 0 means 1.25 times the size | `f32` | points | of the `Kit` style | light and dark alike | the neutral derivation applies |
| `letter_spacing` | Added letter spacing | `f32` | points | of the `Kit` style | light and dark alike | the neutral derivation applies |
| `family` | Which of the families | `FontPurpose` | — | by the style | light and dark alike | the neutral derivation applies |

## Families

The font family of each purpose.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `heading` | Family of headings | `Family` | — | `ty.ui_medium.family` | light and dark alike | the neutral derivation applies |
| `body` | Family of running text | `Family` | — | `ty.ui.family` | light and dark alike | the neutral derivation applies |
| `code` | Family of code | `Family` | — | `ty.mono.family` | light and dark alike | the neutral derivation applies |

## ShapeRoles

Corner radii and line widths.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `small` | Corners of small marks | `f32` | points | `radius.sm` | light and dark alike | the neutral derivation applies |
| `control` | Corners of controls | `f32` | points | `radius.md` | light and dark alike | the neutral derivation applies |
| `panel` | Corners of panels | `f32` | points | `radius.lg` | light and dark alike | the neutral derivation applies |
| `overlay` | Corners of overlays | `f32` | points | `radius.xl` | light and dark alike | the neutral derivation applies |
| `full` | A radius that rounds fully | `f32` | points | `9999.0` | light and dark alike | the neutral derivation applies |
| `line` | Width of a line | `f32` | points | `1.0` | light and dark alike | the neutral derivation applies |
| `line_strong` | Width of a line that marks something | `f32` | points | `2.0` | light and dark alike | the neutral derivation applies |

## Level

One level of depth. The tooltip of a chart takes the floating level.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `surface` | Surface of the level | `Color` | — | `c.page` for page, else `c.bg_base` | light and dark; `c.text_base` on it needs 4.5:1 | the neutral derivation applies |
| `rim` | Light edge, painted before the shadow | `Vec<Shadow>` | — | none | light and dark | the neutral derivation applies |
| `shadow` | Shadow | `Vec<Shadow>` | — | none, `elevation.raised`, `floating`, `overlay` | light and dark | the neutral derivation applies |

## Size

Sizes.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `row` | Row of a grid or list | `f32` | points | of the density: `24.0`, `28.0`, `36.0` | light and dark alike | the neutral derivation applies |
| `touch` | Least size of a target for touch | `f32` | points | `44.0` | light and dark alike | the neutral derivation applies |
| `reading` | Widest running text, for hosts | `f32` | points | `680.0` | light and dark alike | the neutral derivation applies |
| `content` | Widest page content, for hosts | `f32` | points | `1200.0` | light and dark alike | the neutral derivation applies |
| `gutter` | Between the columns of a page, for hosts | `f32` | points | `16.0` | light and dark alike | the neutral derivation applies |

## Breakpoint

Widths from which a class begins; `Breakpoint::class` gives the class of a width.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `small` | Where `Small` begins | `f32` | points | `640.0` | light and dark alike | the neutral derivation applies |
| `medium` | Where `Medium` begins | `f32` | points | `768.0` | light and dark alike | the neutral derivation applies |
| `large` | Where `Large` begins | `f32` | points | `1024.0` | light and dark alike | the neutral derivation applies |
| `wide` | Where `Wide` begins | `f32` | points | `1280.0` | light and dark alike | the neutral derivation applies |

## MotionRoles

Durations and curves, for hosts and themes; the components of this library move as Rune does, which respects reduced motion.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `micro` | A change within a control | `f32` | seconds | `0.1` | light and dark alike | the neutral derivation applies |
| `standard` | A usual change | `f32` | seconds | `0.2` | light and dark alike | the neutral derivation applies |
| `expand` | Something that unfolds | `f32` | seconds | `0.3` | light and dark alike | the neutral derivation applies |
| `page` | A change of page | `f32` | seconds | `0.4` | light and dark alike | the neutral derivation applies |
| `enter` | Curve of what comes: it slows down | `Easing` | — | `Easing::EASE_OUT` | light and dark alike | the neutral derivation applies |
| `leave` | Curve of what goes: it speeds up | `Easing` | — | `Easing::EASE_IN` | light and dark alike | the neutral derivation applies |

## StateRoles

Colors and widths of the states of controls. Contrast is against the page and `c.bg_base`.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `control_edge` | Edge of a field or box | `Color` | — | the quietest mix of `c.icon_muted` and `c.bg_base` that reaches 3:1, or 4.5:1 with increased contrast | light and dark; needs 3:1 | the neutral derivation applies |
| `text_quiet` | Quiet text | `Color` | — | `c.text_muted`, moved toward `c.text_base` until it reaches 4.5:1 | light and dark; needs 4.5:1 | the neutral derivation applies |
| `focus` | Focus ring | `Color` | — | `c.border_focus`, moved toward `c.text_base` only if below 3:1 | light and dark; needs 3:1 | the neutral derivation applies |
| `focus_width` | Width of the focus ring | `f32` | points | `2.0` | light and dark alike | the neutral derivation applies |
| `focus_offset` | Distance of the focus ring from the edge | `f32` | points | `2.0` | light and dark alike | the neutral derivation applies |
| `disabled_opacity` | Opacity of what is disabled, for hosts | `f32` | ratio | `0.5` | light and dark alike | the neutral derivation applies |
| `on_success` | Text on the solid success color | `Color` | — | `c.white` or `c.black`, whichever has more contrast on `c.success.icon` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `on_warning` | Text on the solid warning color | `Color` | — | the same on `c.warning.icon` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `on_danger` | Text on the solid danger color | `Color` | — | the same on `c.danger.icon` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `on_info` | Text on the solid info color | `Color` | — | the same on `c.info.icon` | light and dark; needs 4.5:1 | the neutral derivation applies |

## Scrim

Covers behind overlays.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `dialog` | Behind a dialog | `Color` | — | `c.scrim` | light and dark | the neutral derivation applies |
| `palette` | Behind the command palette | `Color` | — | `c.scrim` | light and dark | the neutral derivation applies |
| `image` | Behind an image view, for hosts | `Color` | — | `c.scrim` | light and dark | the neutral derivation applies |

## IconRoles

Icon sizes.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `small` | Beside small text | `f32` | points | `12.0` | light and dark alike | the neutral derivation applies |
| `regular` | Beside running text | `f32` | points | `16.0` | light and dark alike | the neutral derivation applies |
| `large` | A sign of its own | `f32` | points | `24.0` | light and dark alike | the neutral derivation applies |
| `sign` | Sign of an empty or failed state | `f32` | points | `28.0` | light and dark alike | the neutral derivation applies |
| `stroke` | Stroke width of an outline icon, for hosts | `f32` | points | `1.5` | light and dark alike | the neutral derivation applies |

## CodeTokens

Colors of barcodes. A scanner needs dark modules on a light ground, so both appearances have the same.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `ink` | The dark modules | `Color` | — | black | light and dark alike; needs strong contrast to `paper` | the neutral derivation applies |
| `paper` | The ground with the quiet zone | `Color` | — | white | light and dark alike | the neutral derivation applies |

## MarkTokens

Marks with comments over a view (feature `marks`). A mark has one of six colors, and its number, its form and its comments tell it apart
without the color.

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `line` | Lines and number signs of a mark, by its color | `[Color; 6]` | — | `c.danger.fg`, `c.warning.fg`, `c.success.fg`, `c.info.fg`, `c.icon_accent`, `c.text_base` | light and dark; needs 3:1 on the view and 4.5:1 to `number` | the neutral derivation applies |
| `ground` | The ground of highlighted words, by the color of the mark | `[Color; 6]` | — | `c.danger.icon`, `c.warning.icon`, `c.success.icon`, `c.info.icon`, `c.icon_accent`, `c.icon_muted`, at 0.28 in light and 0.36 in dark | light and dark; the text below needs 4.5:1 | the neutral derivation applies |
| `number` | The number on its sign | `Color` | — | `c.bg_base` | light and dark; needs 4.5:1 to `line` | the neutral derivation applies |
| `drawing` | The line while the user draws | `Color` | — | `c.border_focus` | light and dark; needs 3:1 | the neutral derivation applies |

## ViewerTokens

Files, structured data, images and paged documents (feature `viewers`).

| Field | Purpose | Type | Unit | Neutral derivation | Appearances and states | When omitted |
|---|---|---|---|---|---|---|
| `data_name` | Names in structured data | `Color` | — | `c.text_base` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `data_text` | Texts in structured data | `Color` | — | `c.success.fg` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `data_number` | Numbers in structured data | `Color` | — | `c.info.fg` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `data_word` | `true`, `false` and `null` | `Color` | — | `c.warning.fg` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `search_match` | Background of a search match | `Color` | — | `c.warning.bg` | light and dark | the neutral derivation applies |
| `search_current` | Edge of the current match | `Color` | — | `c.warning.icon` | light and dark; needs 3:1 | the neutral derivation applies |
| `stage` | Ground around pages and images | `Color` | — | `c.page` | light and dark | the neutral derivation applies |
| `paper` | Paper of a page without a picture | `Color` | — | `c.white` | light and dark | the neutral derivation applies |
| `paper_text` | Text on that paper | `Color` | — | `c.black` | light and dark; needs 4.5:1 | the neutral derivation applies |
| `folder` | Sign of a folder | `Color` | — | `c.icon_muted` | light and dark; needs 3:1 | the neutral derivation applies |
| `marks` | The colors to mark an image with, in the order in which they are offered | `[Color; 5]` | — | `c.danger.icon`, `c.warning.icon`, `c.info.icon`, `c.black`, `c.white` | light and dark; the color that was chosen stays in the image | the neutral derivation applies |
