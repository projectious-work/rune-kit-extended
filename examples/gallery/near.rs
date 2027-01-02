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

/// The height of an example that was not drawn yet.
const HEIGHT: f32 = 480.0;

/// The examples of a page below each other. With `only` those far from the visible part are not
/// built; Rune remembers their height and keeps what is read in its place.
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
    let k = k.clone();
    list.growth(GrowthSpec::default()).virtual_rows(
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
