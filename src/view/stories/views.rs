//! The stories of whole views: the Gantt view (`gantt-view`, `gantt-editing`), the document viewer
//! (`document-viewer`) with its data blocks (`document-blocks`) and the dashboard (`dashboard-layouts`). Their data is made beside each view.
//! They are pictures and take no input.

use rune::El;
use rune_kit::Kit;

use super::Story;
use super::page;
#[cfg(feature = "editors")]
use crate::view::comments::story_comments;
#[cfg(feature = "document-view")]
use crate::view::document::story_document;
#[cfg(feature = "editors")]
use crate::view::editor::{story_blocks as story_block_editor, story_markdown};
#[cfg(feature = "embeds")]
use crate::view::embed::story_blocks;
#[cfg(feature = "planning")]
use crate::view::planning::{story_gantt, story_gantt_editing};
#[cfg(feature = "workbench")]
use crate::view::workbench::{story_dashboard, story_docking, story_ribbon};

fn story(
    id: &'static str,
    component: &'static str,
    variant: &'static str,
    feature: &'static str,
    build: fn(&Kit) -> El,
) -> Story {
    Story {
        id,
        component,
        variant,
        states: &["data"],
        feature,
        fixture: "fixed values",
        seed: 0,
        controls: &[],
        expected: &[],
        build,
    }
}

pub(super) fn stories() -> Vec<Story> {
    let mut all = Vec::new();
    #[cfg(feature = "workbench")]
    all.extend([Story {
        states: &["three panels", "one closed"],
        expected: &[("group", "Overview"), ("region", "Revenue")],
        ..story(
            "workbench.dashboard.columns",
            "Dashboard",
            "columns",
            "workbench",
            |kit| page(kit, story_dashboard(kit)),
        )
    }]);
    #[cfg(feature = "workbench")]
    all.extend(frame());
    #[cfg(feature = "planning")]
    all.extend([
        Story {
            states: &["summary", "milestone", "progress", "dependencies"],
            expected: &[("tree-grid", "Schedule")],
            ..story(
                "planning.gantt.reading",
                "GanttView",
                "reading",
                "planning",
                |kit| page(kit, story_gantt(kit)),
            )
        },
        Story {
            states: &["editable", "current task with grips"],
            expected: &[("tree-grid", "Schedule")],
            ..story(
                "planning.gantt.editing",
                "GanttView",
                "editing",
                "planning",
                |kit| page(kit, story_gantt_editing(kit)),
            )
        },
    ]);
    #[cfg(feature = "document-view")]
    all.extend([Story {
        states: &["outline", "search with a match", "image without resolver"],
        expected: &[("navigation", "Contents"), ("image", "A diagram")],
        ..story(
            "document.viewer.search",
            "DocumentView",
            "search",
            "document-view",
            |kit| page(kit, story_document(kit)),
        )
    }]);
    #[cfg(feature = "embeds")]
    all.extend([Story {
        states: &["a drawn chart", "a refused block with its source"],
        expected: &[
            ("group", "Orders per month"),
            ("group", "This block cannot be shown"),
        ],
        ..story(
            "document.embed.blocks",
            "DocumentView",
            "blocks",
            "embeds",
            |kit| page(kit, story_blocks(kit)),
        )
    }]);
    #[cfg(feature = "editors")]
    all.extend(editors());
    all
}

/// The stories of the document editors.
#[cfg(feature = "editors")]
fn editors() -> Vec<Story> {
    vec![
        Story {
            states: &["source beside its preview", "saved"],
            expected: &[("toolbar", "Formatting"), ("document", "Preview")],
            ..story(
                "editor.markdown.split",
                "MarkdownEditor",
                "split",
                "editors",
                |kit| page(kit, story_markdown(kit)),
            )
        },
        Story {
            states: &["every kind of block", "saved"],
            expected: &[("toolbar", "Formatting"), ("table", "Table")],
            ..story(
                "editor.blocks.document",
                "BlockEditor",
                "document",
                "editors",
                |kit| page(kit, story_block_editor(kit)),
            )
        },
        Story {
            states: &["open conversation", "words are gone", "resolved"],
            expected: &[("group", "Comments"), ("button", "Comments: 3")],
            ..story(
                "comments.pane.conversations",
                "Comments",
                "conversations",
                "editors",
                |kit| page(kit, story_comments(kit)),
            )
        },
    ]
}

/// The stories of the parts that frame an application.
#[cfg(feature = "workbench")]
fn frame() -> [Story; 2] {
    [
        Story {
            states: &["two docked groups", "one floating", "one closed"],
            expected: &[("group", "Workspace"), ("tab-panel", "Editor")],
            ..story(
                "workbench.docking.tabs",
                "Docking",
                "tabs",
                "workbench",
                |kit| page(kit, story_docking(kit)),
            )
        },
        Story {
            states: &["large", "small", "switch on", "menu", "disabled"],
            expected: &[("group", "Pages"), ("button", "New page")],
            ..story(
                "workbench.ribbon.groups",
                "Ribbon",
                "groups",
                "workbench",
                |kit| page(kit, story_ribbon(kit)),
            )
        },
    ]
}
