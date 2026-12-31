//! Compiled evidence for `docs/upstream-inventory.md`: one module per entry, named as its identity
//! (upstream-inventory@v2, UPI-013). Each module uses the entry's Rune items and tests what they do
//! at the pinned revision. A removed item stops this build; a closed gap fails its test (UPI-018).
//!
//! The tests run without a window, a GPU or a theme and touch no network, process or file
//! (UPI-017).

#![deny(warnings)]
#![forbid(unsafe_code)]

mod a11y_tree;
mod canvas_shapes;
mod effect_slot;
mod element_shapes;
mod finger_drag;
mod headless_render;
mod kit_editable_grid;
mod kit_ext;
mod kit_markdown;
mod kit_menu;
mod kit_table;
mod pointer_input;
mod text_measure;
mod video_player;
mod wheel_input;
