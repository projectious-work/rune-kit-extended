//! What a ribbon holds.

use rune::Icon;

use crate::model::base::Id;
use crate::view::patterns::{ToolChoice, ToolItem};

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Kind {
    Action,
    Switch(bool),
    Menu(Vec<ToolChoice>),
}

/// A command of a ribbon: a button, a switch or a small menu.
#[derive(Clone, Debug)]
pub struct RibbonItem {
    pub(super) id: Id,
    pub(super) label: String,
    pub(super) icon: &'static Icon,
    pub(super) kind: Kind,
    pub(super) large: bool,
    pub(super) disabled: bool,
}

impl RibbonItem {
    fn new(id: Id, label: impl Into<String>, icon: &'static Icon, kind: Kind) -> RibbonItem {
        RibbonItem {
            id,
            label: label.into(),
            icon,
            kind,
            large: false,
            disabled: false,
        }
    }

    /// A button that does something at once.
    pub fn action(id: Id, label: impl Into<String>, icon: &'static Icon) -> RibbonItem {
        RibbonItem::new(id, label, icon, Kind::Action)
    }

    /// A button that is on or off.
    pub fn switch(id: Id, label: impl Into<String>, icon: &'static Icon, on: bool) -> RibbonItem {
        RibbonItem::new(id, label, icon, Kind::Switch(on))
    }

    /// A button that opens a menu of these choices. The ribbon reports the identity of the choice.
    pub fn menu(
        id: Id,
        label: impl Into<String>,
        icon: &'static Icon,
        choices: impl IntoIterator<Item = ToolChoice>,
    ) -> RibbonItem {
        let choices = choices.into_iter().collect();
        RibbonItem::new(id, label, icon, Kind::Menu(choices))
    }

    /// Draws the command large, with the text below the icon, for the one that a group is about.
    #[must_use]
    pub fn large(mut self) -> RibbonItem {
        self.large = true;
        self
    }

    /// Whether the command cannot be used now.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> RibbonItem {
        self.disabled = disabled;
        self
    }

    /// The same command for the line in a narrow window.
    pub(super) fn tool(&self, keep: u8) -> ToolItem {
        let (id, label) = (self.id.clone(), self.label.clone());
        let tool = match &self.kind {
            Kind::Action => ToolItem::action(id, label),
            Kind::Switch(on) => ToolItem::switch(id, label, *on),
            Kind::Menu(choices) => ToolItem::menu(id, label, choices.iter().cloned()),
        };
        // The large command keeps its text, so that the line says what the tab is about.
        let tool = if self.large {
            tool.icon(self.icon)
        } else {
            tool.icon_only(self.icon)
        };
        let keep = keep.saturating_mul(2).saturating_add(u8::from(self.large));
        tool.keep(keep).disabled(self.disabled)
    }
}

/// Commands that belong together, with a name.
#[derive(Clone, Debug)]
pub struct RibbonGroup {
    pub(super) id: Id,
    pub(super) title: String,
    pub(super) items: Vec<RibbonItem>,
    pub(super) keep: u8,
}

impl RibbonGroup {
    /// The group `title` with these commands.
    pub fn new(
        id: Id,
        title: impl Into<String>,
        items: impl IntoIterator<Item = RibbonItem>,
    ) -> RibbonGroup {
        RibbonGroup {
            id,
            title: title.into(),
            items: items.into_iter().collect(),
            keep: 0,
        }
    }

    /// How long the group stays as it is when room gets short, 0 unless said otherwise. Groups
    /// with a small number get smaller first, and of equal ones the last.
    #[must_use]
    pub fn keep(mut self, rank: u8) -> RibbonGroup {
        self.keep = rank;
        self
    }
}

/// A tab of a ribbon with its groups.
#[derive(Clone, Debug)]
pub struct RibbonTab {
    pub(super) id: Id,
    pub(super) title: String,
    pub(super) groups: Vec<RibbonGroup>,
}

impl RibbonTab {
    /// The tab `title` with these groups.
    pub fn new(
        id: Id,
        title: impl Into<String>,
        groups: impl IntoIterator<Item = RibbonGroup>,
    ) -> RibbonTab {
        RibbonTab {
            id,
            title: title.into(),
            groups: groups.into_iter().collect(),
        }
    }
}
