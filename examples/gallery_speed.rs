//! How long the processor needs for a frame of each page of the gallery, without a window.
//!
//! `cargo run --release --example gallery_speed --all-features [part of a page's id]`
//!
//! Every frame builds the whole page anew, as while somebody types or drags, which is the most that
//! a page can cost. `scroll` also turns the wheel over the middle of the page. A page at rest
//! costs nothing.

// The example measures with the clock and prints what it found.
#![allow(
    clippy::cast_precision_loss,
    clippy::disallowed_methods,
    clippy::print_stdout
)]

// Only the window of the gallery uses these.
#[allow(dead_code)]
#[path = "gallery/app.rs"]
mod app;

use std::time::Instant;

use app::{Gallery, PAGES, Page, catalog};
use rune::{Env, Runtime};

const SIZE: (f32, f32) = (1200.0, 800.0);
const COUNTS: usize = 24;

/// The values that 50 and 95 of 100 stay below.
fn middle_and_most(mut all: Vec<f64>) -> [f64; 2] {
    all.sort_by(f64::total_cmp);
    [50, 95].map(|part| {
        let at = (all.len() * part).div_ceil(100).max(1) - 1;
        all.get(at).copied().unwrap_or_default()
    })
}

fn measure(page: Page, example: Option<&'static str>) -> ([[f64; 2]; 2], usize) {
    let mut gallery = Gallery::new();
    gallery.open(page, example);
    let mut rt = Runtime::new(gallery, app::view, SIZE, Env::new(false, 2.0));
    rt.poll = Some(app::poll);
    for _ in 0..40 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
    let mut times = |scrolls: bool| {
        let one = |at: usize| {
            let start = Instant::now();
            if scrolls {
                let way = if at < COUNTS / 2 { -30.0 } else { 30.0 };
                rt.wheel(700.0, 450.0, way);
            }
            rt.invalidate();
            rt.frame(1.0 / 60.0);
            start.elapsed().as_secs_f64() * 1000.0
        };
        middle_and_most((0..COUNTS).map(one).collect())
    };
    let found = [times(false), times(true)];
    (found, rt.instances.len())
}

fn main() {
    let wanted = std::env::args().nth(1).unwrap_or_default();
    println!("page | example | frame ms | p95 | scroll ms | p95 | shapes");
    for page in PAGES.into_iter().filter(|page| page.id().contains(&wanted)) {
        let examples = catalog::examples(page);
        let ids: Vec<Option<&'static str>> = if examples.is_empty() {
            vec![None]
        } else {
            examples.iter().map(|example| Some(example.id)).collect()
        };
        for example in ids {
            let ([[a, b], [c, d]], shapes) = measure(page, example);
            let name = example.unwrap_or("-");
            let id = page.id();
            println!("{id} | {name} | {a:.2} | {b:.2} | {c:.2} | {d:.2} | {shapes}");
        }
    }
}
