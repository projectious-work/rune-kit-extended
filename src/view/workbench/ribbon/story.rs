//! What the story of the ribbon shows. It takes no input.

use rune::{El, col};
use rune_kit::{Kit, glyphs};

use super::{Ribbon, RibbonGroup, RibbonItem, RibbonState, RibbonTab};
use crate::model::base::Id;

/// The width of the story, in points.
const WIDTH: f32 = 560.0;

/// A tab with two groups, one of them about a large command.
pub(in crate::view) fn story_ribbon(kit: &Kit) -> El {
    let id = Id::new;
    let item = |name: &'static str, label: &'static str, icon| {
        RibbonItem::action(Id::new(name), label, icon)
    };
    let file = RibbonGroup::new(
        id("pages"),
        "Pages",
        [
            item("new", "New page", &glyphs::PLUS).large(),
            item("copy", "Copy", &glyphs::COPY),
            item("lock", "Lock", &glyphs::LOCK).disabled(true),
        ],
    );
    let show = RibbonGroup::new(
        id("show"),
        "Show",
        [
            RibbonItem::switch(id("preview"), "Preview", &glyphs::EYE, true),
            RibbonItem::menu(id("size"), "Size", &glyphs::FIT, []),
        ],
    );
    let tabs = [
        RibbonTab::new(id("start"), "Start", [file, show]),
        RibbonTab::new(id("insert"), "Insert", []),
    ];
    let mut ribbon = Ribbon::<RibbonState>::new("Commands", tabs, |s| s, |s| s);
    ribbon.picture = true;
    let state = RibbonState::new("ribbon", id("start"));
    col()
        .w(WIDTH)
        .child(ribbon.build(&state, kit, &mut Vec::new()).inert())
}
