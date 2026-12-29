//! The stories of the newer form fields and inputs (`forms-and-validation@v2`).

use rune::{El, col};
use rune_kit::Kit;

use super::Story;
use crate::view::patterns::{story_fields, story_groups, story_records};
use crate::view::tokens::measures;

const fn story(
    id: &'static str,
    component: &'static str,
    variant: &'static str,
    build: fn(&Kit) -> El,
) -> Story {
    Story {
        id,
        component,
        variant,
        states: &[],
        feature: "patterns",
        fixture: "fixed texts",
        seed: 0,
        controls: &["Tab", "Enter", "Space"],
        expected: &[],
        build,
    }
}

fn page(kit: &Kit, content: El) -> El {
    col()
        .padding(measures(kit).space.page)
        .fill(kit.c.bg_base)
        .child(content)
}

/// The stories in the order of the specifications.
pub(super) fn stories() -> Vec<Story> {
    vec![
        Story {
            states: &["filled", "required list missing after a submit"],
            controls: &["Tab", "Enter", "Space", "Up", "Down"],
            expected: &[
                ("group", "Delivery day (required)"),
                ("combo-box", "Delivery (required)"),
            ],
            ..story("patterns.form.fields", "Form", "fields", |kit| {
                page(kit, story_fields(kit))
            })
        },
        Story {
            states: &["two rows", "required price missing after a submit"],
            expected: &[
                ("group", "Invoice lines"),
                ("group", "Line 2"),
                ("button", "Remove Line 2"),
                ("button", "Add Line"),
            ],
            ..story("patterns.form.groups", "Form", "groups", |kit| {
                page(kit, story_groups(kit))
            })
        },
        Story {
            states: &["closed with a record", "open rows"],
            controls: &[
                "Tab",
                "Enter",
                "Up",
                "Down",
                "Page Up",
                "Page Down",
                "Escape",
            ],
            expected: &[("listbox", "Customer"), ("option", "Cedar Homes")],
            ..story(
                "patterns.records.default",
                "RecordPicker",
                "default",
                |kit| page(kit, story_records(kit)),
            )
        },
    ]
}
