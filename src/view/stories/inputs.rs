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
    #[allow(unused_mut, reason = "only features add to the list")]
    let mut list = vec![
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
            expected: &[("list-box", "Customer"), ("list-box-option", "Cedar Homes")],
            ..story(
                "patterns.records.default",
                "RecordPicker",
                "default",
                |kit| page(kit, story_records(kit)),
            )
        },
    ];
    #[cfg(feature = "form-designer")]
    list.push(Story {
        feature: "form-designer",
        states: &["a field chosen"],
        controls: &["Tab", "Enter", "Alt+Up", "Alt+Down", "Delete"],
        expected: &[
            ("group", "Form designer"),
            ("button", "Short text"),
            ("text-input", "Name"),
        ],
        ..story(
            "patterns.designer.default",
            "FormDesigner",
            "default",
            |kit| page(kit, crate::view::patterns::story_designer(kit)),
        )
    });
    #[cfg(feature = "special-inputs")]
    list.extend(special());
    list
}

/// The stories of `special-inputs@v1` and `barcodes@v1`.
#[cfg(feature = "special-inputs")]
fn special() -> Vec<Story> {
    use crate::view::patterns::{story_barcodes, story_codes, story_rating, story_signature};
    let own = |story: Story| Story {
        feature: "special-inputs",
        ..story
    };
    vec![
        own(Story {
            states: &["three of five stars", "an average"],
            controls: &["Tab", "Left", "Right", "Home", "End"],
            expected: &[
                ("radio-group", "Quality"),
                ("image", "4.3 of 5 stars (128)"),
            ],
            ..story("patterns.rating.default", "Rating", "default", |kit| {
                page(kit, story_rating(kit))
            })
        }),
        own(Story {
            states: &["half full", "with an error"],
            controls: &["Tab", "digits and letters", "Backspace"],
            expected: &[
                ("text-input", "Account"),
                ("text-input", "Code from the message"),
            ],
            ..story(
                "patterns.masked-input.default",
                "MaskedInput",
                "default",
                |kit| page(kit, story_codes(kit)),
            )
        }),
        own(Story {
            states: &["drawn", "typed", "empty"],
            expected: &[("image", "Signature")],
            ..story(
                "patterns.signature.default",
                "SignaturePad",
                "default",
                |kit| page(kit, story_signature(kit)),
            )
        }),
        own(Story {
            states: &["QR code", "EAN-13", "Code 128", "Code 39"],
            controls: &[],
            expected: &[("image", "Ticket")],
            ..story("patterns.barcode.default", "Barcode", "default", |kit| {
                page(kit, story_barcodes(kit))
            })
        }),
    ]
}
