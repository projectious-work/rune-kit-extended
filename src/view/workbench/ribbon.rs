//! The ribbon: the commands of an application in tabs and named groups (`ribbon`).

mod fold;
mod item;
#[cfg(feature = "stories")]
mod story;
mod view;

use std::collections::BTreeMap;

pub use item::{RibbonGroup, RibbonItem, RibbonTab};
#[cfg(feature = "stories")]
pub(in crate::view) use story::story_ribbon;
pub use view::Ribbon;

use crate::model::base::Id;
use crate::view::patterns::FoldedToolbarState;
use fold::Stage;

/// What a [`Ribbon`] reports.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RibbonEvent {
    /// The user pressed this command or switch, or chose this entry of a menu.
    Chosen(Id),
    /// The commands of this tab show now.
    TabShown(Id),
    /// The user hid everything but the tabs, or showed it again.
    Collapsed(bool),
}

/// The menu that is open. A group may have the same identity as a command.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Open {
    Group(Id),
    Command(Id),
}

/// The state of a [`Ribbon`], which the host stores: the tab that shows, whether only the tabs
/// show, and what the ribbon learned about its room.
#[derive(Clone, Debug)]
pub struct RibbonState {
    key: String,
    tab: Id,
    collapsed: bool,
    open: Option<Open>,
    room: Option<f32>,
    /// The width of a group in a stage as last measured, with what it showed then.
    widths: BTreeMap<(Id, Stage), (String, f32)>,
    /// The line of commands in a narrow window.
    line: FoldedToolbarState,
}

impl RibbonState {
    /// The state of the ribbon under the element key `key`, which starts with `tab`.
    pub fn new(key: impl Into<String>, tab: Id) -> RibbonState {
        let key = key.into();
        RibbonState {
            line: FoldedToolbarState::new(format!("{key}/line")),
            key,
            tab,
            collapsed: false,
            open: None,
            room: None,
            widths: BTreeMap::new(),
        }
    }

    /// The tab that shows. Where the ribbon has no such tab, it shows the first one.
    pub fn tab(&self) -> &Id {
        &self.tab
    }

    /// Shows another tab. This reports no event.
    pub fn show(&mut self, tab: Id) {
        self.tab = tab;
        self.open = None;
    }

    /// Whether only the tabs show.
    pub fn collapsed(&self) -> bool {
        self.collapsed
    }

    /// Shows only the tabs, or everything. This reports no event.
    pub fn collapse(&mut self, collapsed: bool) {
        self.collapsed = collapsed;
        self.open = None;
    }
}
