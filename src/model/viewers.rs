//! Module `model.viewers`: what the viewers and the file manager show and change, without drawing:
//! structured data (`json-tree`), files (`file-manager`), paged documents (`page-view`) and the
//! edits of an image (`image-editing`).

mod files;
mod image;
mod json;
mod json_aid;
mod json_edit;
mod json_tree;
mod pages;

pub use files::{FileEntry, FileList, FileNameFault, FileOrder};
pub use image::{ImageEdits, ImageMark, MarkForm, RasterImage};
pub(crate) use image::{LEAST, MARKS, POINTS};
pub use json::{JsonDocument, JsonError, JsonFault, JsonKind, JsonLimits};
pub use json_edit::{JsonChange, JsonEdit, JsonRefusal};
pub(crate) use json_edit::{is_number, quote};
pub use json_tree::{JsonRow, JsonTree};
pub(crate) use pages::SHARES;
pub use pages::{PageDocument, PageMatch, PagePart, PageSize, PageZoom};
