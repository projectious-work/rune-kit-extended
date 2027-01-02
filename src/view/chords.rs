//! Module `view.chords`: pictures of how the fingers stand, tablature, and songs with chords over
//! their words (`chords`).

mod diagram;
#[cfg(feature = "file-export")]
mod export;
mod lyrics;
mod song;
#[cfg(feature = "stories")]
mod story;
mod tab;

pub use diagram::ChordDiagram;
pub use song::{SongEvent, SongState, SongView};
#[cfg(feature = "stories")]
pub(in crate::view) use story::{story_diagrams, story_song, story_tab};
pub use tab::{TabState, TabView};

use rune::{Color, TextStyle};
use rune_kit::Kit;

use crate::model::base::effort::Room;
use crate::model::chords::{Metrics, Role};
use crate::model::form::revealed;
use crate::view::tokens::{ChartTokens, Design, caption, text_roles};

/// The colors, sizes and fonts that the parts of this module share.
struct Look {
    font: TextStyle,
    metrics: Metrics,
    current: Color,
    strand: Color,
    edge: Color,
    note: Color,
    on_note: Color,
    quiet: Color,
    over: Color,
}

impl Look {
    fn of(kit: &Kit) -> Look {
        let roles = text_roles(kit);
        let font = roles.style(roles.body);
        let chart = kit.ext::<ChartTokens>();
        let state = kit.ext::<Design>().state;
        Look {
            font: TextStyle {
                weight: font.weight.max(500.0),
                ..font
            },
            metrics: Metrics {
                size: font.size,
                small: caption(kit).size,
                fine: chart.guide_width,
                line: chart.axis_width,
                strong: chart.strong_width,
            },
            current: kit.c.text_accent.alpha(0.18),
            strand: state.control_edge,
            edge: kit.c.text_muted,
            note: kit.c.text_strong,
            on_note: kit.c.bg_base,
            quiet: state.text_quiet,
            over: kit.c.text_accent,
        }
    }

    fn color(&self) -> impl Fn(Role) -> Color + use<> {
        let colors = [
            self.current,
            self.strand,
            self.edge,
            self.note,
            self.on_note,
            self.quiet,
            self.over,
        ];
        move |role| match role {
            Role::Current => colors[0],
            Role::Strand => colors[1],
            Role::Edge => colors[2],
            Role::Note => colors[3],
            Role::OnNote => colors[4],
            Role::Quiet => colors[5],
            Role::Over => colors[6],
        }
    }
}

/// A text of the author as it is shown: hidden signs by their code, and one that is too much work ends
/// early.
fn shown(text: &str, room: &Room) -> String {
    let text = revealed(text.trim()).into_owned();
    room.coded(room.text(text))
}

/// The width of the window without its margins: the most that anything can have.
fn window(kit: &Kit) -> f32 {
    let window = rune::memo::window_size().map_or(f32::INFINITY, |(width, _)| width);
    let room = window - 2.0 * crate::view::tokens::measures(kit).size.gutter;
    if room.is_finite() { room } else { 800.0 }
}
