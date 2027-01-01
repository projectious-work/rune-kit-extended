//! The page with all kinds of Mermaid diagrams draws only the examples near the one in view.
//!
//! In a browser Rune draws diagrams beside the page and keeps the last 24. A page with more asks for
//! the first ones again as soon as the last ones are drawn, without an end, and flickers.

use rune::{El, Live, Tx, el};

use super::Gallery;
use super::pages::Page;

/// The page whose diagrams are more than Rune keeps.
const MANY: &str = "rune-diagrams";
/// How many examples are drawn before and after the one in view. Any seven have at most 20 diagrams.
const AROUND: usize = 3;
/// The height of an example that was not drawn yet.
const HEIGHT: f32 = 480.0;

/// Which examples are drawn.
#[derive(Default)]
pub struct Near {
    /// Whether only those in view are drawn.
    pub only: bool,
    /// The example that came into view last.
    at: usize,
    /// Where the examples were drawn last.
    drawn: Vec<Live<[f32; 4]>>,
}

impl Near {
    /// Another page or example is open.
    pub fn start(&mut self) {
        self.only |= cfg!(target_arch = "wasm32");
        self.at = 0;
        self.drawn = (0..super::catalog::examples(Page::from_id(MANY).unwrap_or(Page::Start))
            .len())
            .map(|_| Live::new([0.0; 4]))
            .collect();
    }
}

/// The example at this place of the page, or the room for it where it is far from view.
pub fn example(state: &Gallery, page: Page, at: usize, whole: impl FnOnce() -> El) -> El {
    let near = &state.near;
    let Some(place) = near
        .drawn
        .get(at)
        .filter(|_| near.only && page.id() == MANY)
    else {
        return whole();
    };
    let example = if at.abs_diff(near.at) <= AROUND {
        whole().drawn_rect_into(place)
    } else {
        let [_, _, _, height] = place.get();
        let height = if height > 0.0 { height } else { HEIGHT };
        el().w_full().h(height).key(format!("far/{at}"))
    };
    example.on_visible(move |s: &mut Gallery, seen, _: &mut Tx| {
        if seen {
            s.near.at = at;
        }
    })
}
