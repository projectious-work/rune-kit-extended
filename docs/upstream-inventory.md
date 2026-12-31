# Upstream inventory

What Rune and Rune Kit provide for roadmap phases E0 and E1, for the later 3D and video slots, and for the
export and touch, at the pinned revision. Format: `upstream-inventory@v2`. Each entry has a tested module
`upstream/src/<id>.rs`; run them from the repository root with
`cargo test --manifest-path upstream/Cargo.toml --locked --target-dir target/upstream`.

Rune revision: `6e57ad774e94b3409cd24ba138678b43e7e9ff5a`
Reviewed: 2026-12-31

Classes: `R` reuse, `E` extend, `N` new, `V` verify (the result needs a GPU, a window or a media
decoder and was not observed).

| ID | Capability | Items | Features | Class | Gap | Roadmap |
|---|---|---|---|---|---|---|
| `kit_ext` | token groups as typed extensions of the Kit | `rune_kit::KitExt`, `rune_kit::Kit::ext`, `rune_kit::Kit::with_ext` | — | `E` | — | `F-04` |
| `canvas_shapes` | drawing shapes, clipped to the element | `rune::canvas`, `rune::Shape`, `rune::El::clip_rounded` | `rune/uber-shaders` | `E` | The frame snapshot records no canvas shape, only that it dropped one, so a headless test cannot read drawn marks from it | `F-03`, `F-10`, `F-11` |
| `pointer_input` | pointer position in the element's own points | `rune::El::on_pointer_move_local`, `rune::PointerEvent` | — | `R` | — | `F-03`, `F-10`, `F-11` |
| `wheel_input` | wheel events on a drawing | `rune::El::on_wheel`, `rune::Runtime::wheel_event`, `rune::WheelEvent` | — | `R` | — | `F-03`, `F-10`, `F-11` |
| `text_measure` | measuring text for labels and ticks | `rune::text::measure` | — | `R` | — | `F-10`, `F-11` |
| `a11y_tree` | role and name in the accessibility tree | `rune::El::role`, `rune::El::label`, `rune::Runtime::accessibility_json` | `rune/json` | `R` | — | `F-06`, `F-08`, `F-09`, `F-11` |
| `headless_render` | stepping a view and reading its frame without a window | `rune::Runtime::step_headless`, `rune::Runtime::frame_snapshot`, `rune::Runtime::paint_subtree_at_scale` | `rune/headless` | `R` | — | `F-03`, `F-04`, `F-08` |
| `kit_table` | virtualized table | `rune_kit::Table`, `rune_kit::TableColumn`, `rune_kit::TableState` | `rune-kit/table` | `E` | A column cannot carry a filter; the header sort holds one column | `F-08` |
| `kit_editable_grid` | grid with cell editing and paste | `rune_kit::EditableGrid`, `rune_kit::GridColumn`, `rune_kit::GridEditState` | `rune-kit/table` | `E` | Columns cannot be frozen; selection and an open edit are kept by row position, not by row identity | `F-08`, `F-45` |
| `kit_markdown` | Markdown renderer | `rune_kit::Markdown`, `rune_kit::MarkdownStyle` | `rune-kit/markdown` | `E` | — | `F-09`, `F-45` |
| `kit_menu` | menus | `rune_kit::Menu`, `rune_kit::MenuState` | `rune-kit/menu` | `R` | — | `F-08` |
| `effect_slot` | a slot in the view that the application paints with its own GPU pass | `rune::effect`, `rune::Compositor`, `rune::App::compositor` | — | `V` | — | `F-58`, `F-51` |
| `video_player` | video playback inside an element | `rune::Player`, `rune::El::video` | `rune/media` | `V` | — | — |
| `element_shapes` | the lines, areas and texts of an element as data | — | — | `N` | An element gives its pixels only, not what it draws | `F-70`, `F-121` |
| `finger_drag` | dragging a view with a finger, while the press of a mouse belongs to its controls | `rune::El::on_gesture_arena`, `rune::GestureArena`, `rune::PanRecognizer` | — | `E` | A recognizer cannot be for fingers only | `F-66` |

## Notes

- `canvas_shapes`: a real window needs the Cargo feature `rune/uber-shaders` to draw lines and
  triangles; without it Rune skips them. Headless tests do not show this.
- `canvas_shapes`: a shape is not limited to its element by itself; a component must call
  `clip_rounded`. Rendering pixels on the CPU (`rune/cpu-boot`, `rune/png`) may let a test see drawn
  marks; this inventory did not try it.
- `kit_table`: selection is kept by row identity and survives a re-sort.
- `video_player`: no roadmap item of E0 or E1 uses it.

## Issue drafts

The owner files these; agents do not.

### canvas_shapes: Include canvas shapes in the semantic frame snapshot

Reproducer: `canvas_shapes`, test `gap_shapes_are_missing_from_the_frame_snapshot`
Expected: `Runtime::frame_snapshot` describes the rectangles and strokes of a `canvas` element as paint
commands, so that a headless test can check what a chart draws.
Actual: the commands are those of an empty canvas, and `diagnostics` holds an `UnsupportedPaint` with
the feature `shape`.
Filed: no

### kit_table: Column filters in Table

Reproducer: `kit_table`, the `compile_fail` doc test of the module
Expected: a `TableColumn` can declare a filter, and `TableState` holds the filter values, so that an
application filters its rows the way it sorts them today.
Actual: there is no such method; each application builds the filter controls and their state itself.
Filed: no

### kit_table: Sorting by several columns

Reproducer: `kit_table`, test `gap_the_header_sort_holds_one_column`
Expected: a second sort column ranks after the first, and `TableState::sort` reports both in order.
Actual: `TableState` holds one column and direction; a second sort replaces the first.
Filed: no

### kit_editable_grid: Frozen columns in EditableGrid

Reproducer: `kit_editable_grid`, the `compile_fail` doc test of the module
Expected: `EditableGrid` freezes leading and trailing columns, as `Table` does with `frozen_columns`
and `frozen_trailing_columns`.
Actual: `EditableGrid` has no such methods.
Filed: no

### kit_editable_grid: Keep the cell selection with its row when the rows change

Reproducer: `kit_editable_grid`, test `gap_the_selection_stays_at_its_position`
Expected: after the application re-sorts, filters or replaces rows, the selection follows the row
identity given by `row_id`.
Actual: the selection is a row and column index; copying after a re-sort copies another row.
Filed: no

### kit_editable_grid: An open edit must not move to another row

Reproducer: `kit_editable_grid`, test `gap_an_open_edit_is_reported_for_another_row`
Expected: when the rows change while a cell is edited, the commit names the row that was edited, or the
edit is cancelled.
Actual: the commit carries the old row's previous value and the position that another row now holds; an
application that applies it by position overwrites the wrong record.
Filed: no

### element_shapes: The shapes of an element as data

Reproducer: `element_shapes`, the `compile_fail` doc test of the module
Expected: a mounted element gives the lines, areas, texts and pictures that it draws, with their places, so that an application
can save it as SVG or PDF.
Actual: there are only the pixels, from `Runtime::paint_subtree_at_scale`.
Filed: no

### finger_drag: Recognizers for fingers only

Reproducer: `finger_drag`, the `compile_fail` doc test of the module and the test `gap_a_mouse_drags_like_a_finger`
Expected: the function that adds recognizers to the arena learns whether a finger or a mouse began the gesture, so that a
finger scrolls a view and a mouse presses the controls in it.
Actual: a recognizer takes part in the gestures of both.
Filed: no
