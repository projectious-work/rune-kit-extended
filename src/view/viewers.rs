//! Module `view.viewers`: structured data as a tree (`json-tree`), images one after the other and
//! two images over each other (`media-views`), paged documents (`page-view`) and the editing of an
//! image (`image-editing`).
//!
//! The library reads no file and decodes no document. The host supplies images as Rune's `Pixels`.

mod carousel;
mod compare;
mod image_editor;
mod image_state;
mod json;
mod page_state;
mod page_view;
mod picture;

#[cfg(feature = "marks")]
pub(in crate::view) use carousel::Link as CarouselLink;
pub use carousel::{Carousel, CarouselState};
pub use compare::{CompareState, ImageCompare};
pub use image_editor::{ImageEditor, ImageEditorEvent};
pub use image_state::{ImageEditorState, ImageTool};
pub use json::{JsonTreeState, JsonTreeView};
pub use page_state::{PageContent, PageViewEvent, PageViewState};
#[cfg(feature = "marks")]
pub(in crate::view) use page_view::Link as PageLink;
pub use page_view::PageView;
pub use picture::MediaItem;

#[cfg(feature = "stories")]
pub(super) use carousel::story_carousel;
#[cfg(feature = "stories")]
pub(super) use compare::story_compare;
#[cfg(feature = "stories")]
pub(super) use image_editor::story_editor;
#[cfg(feature = "stories")]
pub(super) use json::story_json;
#[cfg(feature = "stories")]
pub(super) use page_view::story_pages;
