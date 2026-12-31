//! The texts of narrow layouts and of the application frame for phones (`narrow-layouts`,
//! `mobile-shell`).

use rune_kit::{Kit, KitExt};

/// The texts of narrow layouts and of the application frame for phones, in English by default. The
/// `Kit` carries them, so a host replaces them once with `Kit::with_ext`.
#[derive(Clone, Debug, PartialEq)]
pub struct MobileMessages {
    /// The button that opens the choices of the order above a grid shown as cards.
    pub cards_sort: String,
    /// The same button when the rows have an order: `{label}` names the first column.
    pub cards_sorted: String,
    /// The value `{value}` of the column `{label}`, in the name of a card.
    pub cards_value: String,
    /// The button that shows the content of the folded panel `{title}`.
    pub panel_unfold: String,
    /// The button that folds the panel `{title}`.
    pub panel_fold: String,
    /// The button that opens what has no room, and the title of that menu.
    pub more: String,
    /// The name of a line of buttons that act on what is shown.
    pub tools: String,
    /// The name of the navigation of an application.
    pub navigation: String,
    /// The name of a destination `{label}` with `{count}` new things.
    pub badge: String,
    /// The button that leaves a page.
    pub back: String,
    /// The button that closes a sheet.
    pub close: String,
    /// The handle that makes a sheet higher or lower.
    pub resize: String,
    /// The button that loads the content again.
    pub refresh: String,
    /// What pulled content says before the finger lets go.
    pub release: String,
    /// While the content loads again.
    pub refreshing: String,
}

impl Default for MobileMessages {
    fn default() -> MobileMessages {
        MobileMessages {
            cards_sort: "Sort".into(),
            cards_sorted: "Sorted by {label}".into(),
            cards_value: "{label}: {value}".into(),
            panel_unfold: "Show {title}".into(),
            panel_fold: "Fold {title}".into(),
            more: "More".into(),
            tools: "Actions".into(),
            navigation: "Navigation".into(),
            badge: "{label}, {count} new".into(),
            back: "Back".into(),
            close: "Close".into(),
            resize: "Resize".into(),
            refresh: "Refresh".into(),
            release: "Release to refresh".into(),
            refreshing: "Refreshing".into(),
        }
    }
}

impl KitExt for MobileMessages {
    fn derive(_: &Kit) -> MobileMessages {
        MobileMessages::default()
    }
}
