//! The pages and appearances of `interfaces.toml`.

use rune_kit_extended::rune_kit::Kit;

/// A page of the gallery, in navigation order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// The values of this build.
    Overview,
    /// The four plot scenes.
    Plot,
    /// The clip.
    Video,
    /// A capability area without a component yet.
    Planned(&'static Planned),
}

/// What a planned page says.
#[derive(Debug, PartialEq, Eq)]
pub struct Planned {
    /// The page identity.
    pub id: &'static str,
    /// The page title.
    pub title: &'static str,
    /// The roadmap items of the notice.
    pub roadmap: &'static str,
}

macro_rules! planned {
    ($id:literal, $title:literal, $roadmap:literal) => {
        Page::Planned(&Planned {
            id: $id,
            title: $title,
            roadmap: $roadmap,
        })
    };
}

/// Every page, in the order of `page`.
pub const PAGES: [Page; 10] = [
    Page::Overview,
    Page::Plot,
    Page::Video,
    planned!("patterns", "Forms and patterns", "F-06, F-05, F-07"),
    planned!("data-grid", "Data grid", "F-08, F-14, F-15"),
    planned!("charts", "Charts", "F-10, F-11, F-12, F-16, F-17"),
    planned!("planning", "Planning", "F-13, F-18, F-19"),
    planned!("documents", "Documents", "F-09, F-20"),
    planned!("workbench", "Workbenches", "F-45, F-37, F-21"),
    planned!(
        "scenes",
        "Scenes and simulation",
        "F-49, F-50, F-51, F-52, F-53, F-54"
    ),
];

impl Page {
    /// The identity used in keys and recordings.
    pub fn id(self) -> &'static str {
        match self {
            Page::Overview => "overview",
            Page::Plot => "plot",
            Page::Video => "video",
            Page::Planned(p) => p.id,
        }
    }

    /// The title in the navigation and the header.
    pub fn title(self) -> &'static str {
        match self {
            Page::Overview => "Overview",
            Page::Plot => "Plot trial",
            Page::Video => "Video",
            Page::Planned(p) => p.title,
        }
    }

    /// The page with this identity.
    pub fn from_id(id: &str) -> Option<Page> {
        PAGES.into_iter().find(|p| p.id() == id)
    }
}

/// An appearance of `interfaces.toml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    /// `Kit::neutral(false)`.
    Light,
    /// `Kit::neutral(true)`.
    Dark,
}

impl Appearance {
    /// Both, in the order of the control.
    pub const ALL: [Appearance; 2] = [Appearance::Light, Appearance::Dark];

    /// The identity used in keys and recordings.
    pub fn id(self) -> &'static str {
        match self {
            Appearance::Light => "light",
            Appearance::Dark => "dark",
        }
    }

    /// The label of the control.
    pub fn title(self) -> &'static str {
        match self {
            Appearance::Light => "Light",
            Appearance::Dark => "Dark",
        }
    }

    /// The Kit that every color, size and font comes from (`GAL-010`).
    pub fn kit(self) -> Kit {
        Kit::neutral(self == Appearance::Dark)
    }
}
