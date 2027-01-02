//! Module `view.viewers`: structured data as a tree (`json-tree`), images one after the other and
//! two images over each other (`media-views`), paged documents (`page-view`) and the editing of an
//! image (`image-editing`).
//!
//! The library reads no file and decodes no document. The host supplies images as Rune's `Pixels`.

#[cfg(feature = "carousel")]
mod carousel;
#[cfg(feature = "image-compare")]
mod compare;
#[cfg(feature = "image-editor")]
mod image_editor;
#[cfg(feature = "image-editor")]
mod image_state;
#[cfg(feature = "json-tree")]
mod json;
#[cfg(feature = "page-view")]
mod page_state;
#[cfg(feature = "page-view")]
mod page_view;
mod picture;

#[cfg(feature = "carousel")]
pub use carousel::{Carousel, CarouselState};
#[cfg(feature = "image-compare")]
pub use compare::{CompareState, ImageCompare};
#[cfg(feature = "image-editor")]
pub use image_editor::{ImageEditor, ImageEditorEvent};
#[cfg(feature = "image-editor")]
pub use image_state::{ImageEditorState, ImageTool};
#[cfg(feature = "json-tree")]
pub use json::{JsonTreeState, JsonTreeView};
#[cfg(feature = "page-view")]
pub use page_state::{PageContent, PageViewEvent, PageViewState};
#[cfg(feature = "page-view")]
pub use page_view::PageView;
pub use picture::MediaItem;

#[cfg(all(feature = "carousel", feature = "stories"))]
pub(super) use carousel::story_carousel;
#[cfg(all(feature = "image-compare", feature = "stories"))]
pub(super) use compare::story_compare;
#[cfg(all(feature = "image-editor", feature = "stories"))]
pub(super) use image_editor::story_editor;
#[cfg(all(feature = "json-tree", feature = "stories"))]
pub(super) use json::story_json;
#[cfg(all(feature = "page-view", feature = "stories"))]
pub(super) use page_view::story_pages;
