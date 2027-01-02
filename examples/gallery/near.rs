//! The examples of a page, of which a browser draws only those near the visible part.
//!
//! A browser has one thread for everything, and a page can have thirteen large examples. Rune also
//! keeps only the last 24 Mermaid diagrams there: a page that draws more asks for the first ones
//! again as soon as the last ones are drawn, without an end, and flickers.

use rune::{El, GrowthSpec, col};
use rune_kit::Kit;

use super::Gallery;
use super::catalog::{self, Example};
use super::pages::Page;

/// The page whose diagrams are more than Rune keeps.
const MANY: &str = "rune-diagrams";
/// The height of an example that was not drawn yet.
const HEIGHT: f32 = 480.0;

/// The examples of a page below each other. With `only` those far from the visible part are neither laid
/// out nor drawn; Rune remembers their height and keeps what is read in its place.
///
/// The view still builds each of them, because an example puts its open lists and windows into
/// `Gallery::layers`, which the view collects. Only the diagrams, which have none, are built when they
/// come near.
pub fn examples(
    state: &Gallery,
    k: &Kit,
    page: Page,
    only: bool,
    gap: f32,
    one: impl Fn(&Gallery, &Kit, Page, &'static Example) -> El + 'static,
) -> El {
    let all = catalog::examples(page);
    let list = col()
        .key(format!("examples/{}", page.id()))
        .w_full()
        .gap(gap);
    if !only {
        return list.children(all.iter().map(|e| one(state, k, page, e)));
    }
    let list = list.growth(GrowthSpec::default());
    if page.id() != MANY {
        let rows = all.iter().map(|e| one(state, k, page, e));
        return list.virtualize(HEIGHT).children(rows);
    }
    let k = k.clone();
    list.virtual_rows(
        all.len(),
        HEIGHT,
        move |_: &Gallery, at| key(&all[at]).into(),
        move |s: &Gallery, at| one(s, &k, page, &all[at]),
    )
}

/// The key of an example on its page.
pub fn key(example: &Example) -> String {
    format!("example/{}", example.id)
}
