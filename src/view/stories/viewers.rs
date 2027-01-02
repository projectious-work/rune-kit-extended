//! The stories of the viewers: structured data (`json-tree`), images (`media-views`), files
//! (`file-manager`), paged documents (`page-view`) and the editing of images (`image-editing`).
//! Their data is made beside each view. They are pictures and take no input.

use rune::El;
use rune_kit::Kit;

use super::{Story, page};
use crate::view::files::story_file_manager;
use crate::view::viewers::{
    story_carousel, story_compare, story_editor, story_json, story_json_edit, story_pages,
};

pub(super) fn stories() -> Vec<Story> {
    let story = |id, component, variant, states, build: fn(&Kit) -> El| Story {
        id,
        component,
        variant,
        states,
        feature: "viewers",
        fixture: "fixed values",
        seed: 0,
        controls: &[],
        expected: &[],
        build,
    };
    vec![
        Story {
            expected: &[("tree", "Order")],
            ..story(
                "viewers.json-tree.open",
                "JsonTreeView",
                "open",
                &["objects", "list", "each kind of value", "match"],
                |kit| page(kit, story_json(kit)),
            )
        },
        Story {
            expected: &[("tree", "Order")],
            ..story(
                "viewers.json-tree.edit",
                "JsonTreeView",
                "edit",
                &["a value in its field", "a value that is no number"],
                |kit| page(kit, story_json_edit(kit)),
            )
        },
        Story {
            expected: &[("group", "Rooms")],
            ..story(
                "viewers.carousel.images",
                "Carousel",
                "images",
                &["second of three", "caption", "an image that failed"],
                |kit| page(kit, story_carousel(kit)),
            )
        },
        Story {
            expected: &[("slider", "Divider between Before and After")],
            ..story(
                "viewers.image-compare.halves",
                "ImageCompare",
                "halves",
                &["divider", "captions"],
                |kit| page(kit, story_compare(kit)),
            )
        },
        Story {
            expected: &[("list-box", "Files")],
            ..story(
                "viewers.file-manager.rows",
                "FileManager",
                "rows",
                &["folder", "chosen", "read only"],
                |kit| page(kit, story_file_manager(kit)),
            )
        },
        Story {
            expected: &[("document", "Offer.pdf")],
            ..story(
                "viewers.page-view.pages",
                "PageView",
                "pages",
                &["page", "matches", "loading"],
                |kit| page(kit, story_pages(kit)),
            )
        },
        Story {
            expected: &[("image", "Stripes with an arrow, cut at all sides")],
            ..story(
                "viewers.image-editor.crop",
                "ImageEditor",
                "crop",
                &["frame of the cut", "mark"],
                |kit| page(kit, story_editor(kit)),
            )
        },
    ]
}
