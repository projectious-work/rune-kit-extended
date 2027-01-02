//! Module `model.viewers`: what the viewers and the file manager show and change, without drawing:
//! structured data (`json-tree`), files (`file-manager`), paged documents (`page-view`) and the
//! edits of an image (`image-editing`).

#[cfg(feature = "file-manager")]
mod files;
#[cfg(feature = "image-editor")]
mod image;
#[cfg(feature = "json-tree")]
mod json;
#[cfg(feature = "json-tree")]
mod json_aid;
#[cfg(feature = "json-tree")]
mod json_tree;
#[cfg(feature = "page-view")]
mod pages;

#[cfg(feature = "file-manager")]
pub use files::{FileEntry, FileList, FileNameFault, FileOrder};
#[cfg(feature = "image-editor")]
pub use image::{ImageEdits, ImageMark, MarkForm, RasterImage};
#[cfg(feature = "image-editor")]
pub(crate) use image::{LEAST, MARKS, POINTS};
#[cfg(feature = "json-tree")]
pub use json::{JsonDocument, JsonError, JsonFault, JsonKind, JsonLimits};
#[cfg(feature = "json-tree")]
pub use json_tree::{JsonRow, JsonTree};
#[cfg(feature = "page-view")]
pub(crate) use pages::SHARES;
#[cfg(feature = "page-view")]
pub use pages::{PageDocument, PageMatch, PagePart, PageSize, PageZoom};
