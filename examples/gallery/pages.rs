//! The pages and appearances of `interfaces.toml`.

use rune::Shadow;
use rune_kit_extended::rune_kit::{Kit, KitExt, RadioLook};
use rune_kit_extended::view::tokens::Design;

/// A page of the gallery, in navigation order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// The values of this build.
    Overview,
    /// The four plot scenes.
    Plot,
    /// The clip.
    Video,
    /// Forms, navigation, states and the command palette.
    Patterns,
    /// The data grid with 10,000 orders.
    DataGrid,
    /// The document viewer.
    Documents,
    /// Charts and sparklines.
    Charts,
    /// A Gantt chart.
    Planning,
    /// A grid with a linked chart and note.
    Workbench,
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
    Page::Patterns,
    Page::DataGrid,
    Page::Charts,
    Page::Planning,
    Page::Documents,
    Page::Workbench,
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
            Page::Patterns => "patterns",
            Page::DataGrid => "data-grid",
            Page::Documents => "documents",
            Page::Charts => "charts",
            Page::Planning => "planning",
            Page::Workbench => "workbench",
            Page::Planned(p) => p.id,
        }
    }

    /// The title in the navigation and the header.
    pub fn title(self) -> &'static str {
        match self {
            Page::Overview => "Overview",
            Page::Plot => "Plot trial",
            Page::Video => "Video",
            Page::Patterns => "Forms and patterns",
            Page::DataGrid => "Data grid",
            Page::Documents => "Documents",
            Page::Charts => "Charts",
            Page::Planning => "Planning",
            Page::Workbench => "Workbenches",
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
    /// The light neutral Kit with more contrast.
    Light,
    /// The dark neutral Kit with more contrast.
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

    /// The Kit that every color, size and font comes from (`GAL-010`), with the design layer
    /// attached. The plain neutral Kit draws the edges of controls almost in the color of the
    /// background; here they reach a contrast of 3 to 1 and texts 4.5 to 1.
    pub fn kit(self) -> Kit {
        let kit = Kit::neutral(self == Appearance::Dark).increased_contrast();
        let mut design = Design::derive(&kit);
        // The stronger of the gallery's own edge and the one of the layer: each falls short of
        // 3 to 1 in one of the appearances.
        let own = kit.c.icon_muted.mix(kit.c.bg_base, 0.3);
        let neutral = design.state.control_edge;
        let dark = self == Appearance::Dark;
        let edge = if (neutral.luminance() > own.luminance()) == dark {
            neutral
        } else {
            own
        };
        design.state.control_edge = edge;
        // Fields, unchecked boxes, focus and quiet text.
        let mut kit = design.apply(kit);
        // Rune takes checked boxes, radios and buttons from fields that the layer does not set.
        kit.c.std_border = edge;
        kit.metrics.radio_look = Some(RadioLook {
            border_width: 1.0,
            unchecked_border: Some(edge),
            checked_border: Some(edge),
            ..RadioLook::kit(&kit)
        });
        kit.elevation.button_neutral = vec![Shadow {
            spread: 1.0,
            color: edge,
            ..Shadow::default()
        }];
        kit
    }
}
