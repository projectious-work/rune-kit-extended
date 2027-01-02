//! Runs a LaTeX document with the engine of this project and saves its pages as Rune draws them:
//! `latex_pages <file.tex> bytes [<stored state> [<pixels per
//! inch>]]`. Times go to the screen.

#![allow(
    clippy::disallowed_methods,
    reason = "a program of its own, not the library"
)]

#[path = "../../crates/tex/examples/folder/mod.rs"]
mod folder;

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use rune_kit_extended::model::typeset::Sheet;
use rune_kit_extended::rune::image::ImageCache;
use rune_kit_extended::rune::{Cx, El, Env, Pixels, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::typeset::SheetView;

struct App {
    sheet: Sheet,
    kit: Kit,
    scale: f32,
    images: Arc<ImageCache>,
}

/// A picture file as its pixels.
fn read(images: &ImageCache, file: &Arc<[u8]>) -> Option<Pixels> {
    let image = images.load(Arc::clone(file));
    image.wait().ok()?;
    image.with_mip(0, |w, h, pixels| {
        // The cache keeps colours times their density.
        let straight = pixels.as_chunks::<4>().0.iter().flat_map(|p| {
            let density = u32::from(p[3]).max(1);
            let color = |n: u8| u8::try_from(u32::from(n) * 255 / density).unwrap_or(255);
            [color(p[0]), color(p[1]), color(p[2]), p[3]]
        });
        Pixels::from_rgba(w, h, straight.collect())
    })
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    SheetView::new(&app.sheet)
        .scale(app.scale)
        .pictures({
            let images = Arc::clone(&app.images);
            move |file| read(&images, file)
        })
        .build("page", &app.kit)
}

include!("paint.rs");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = std::env::args()
        .nth(1)
        .ok_or("the name of a file is missing")?;
    let file = Path::new(&file);
    let density = std::env::args()
        .nth(4)
        .map_or(Ok(96.0), |d| d.parse::<f32>())?;
    let scale = density / 72.0;
    let begin = Instant::now();
    let outcome = folder::run_file(file)?;
    let ran = begin.elapsed();
    let begin = Instant::now();
    let sheets = Sheet::all(&outcome.drawing);
    println!("run {ran:?}, sheets {:?}", begin.elapsed());
    for error in &outcome.errors {
        println!("{error}");
    }
    for (i, sheet) in sheets.into_iter().enumerate() {
        let size = [sheet.width(), sheet.height()].map(|v| v as f32 * scale);
        let app = App {
            sheet,
            kit: Kit::neutral(false),
            scale,
            images: Arc::new(ImageCache::new(Arc::new(|| {}))),
        };
        let begin = Instant::now();
        let mut rt = Runtime::new(app, view, (size[0], size[1]), Env::new(false, 1.0));
        rt.frame(1.0 / 60.0);
        let first = begin.elapsed();
        rt.frame(1.0 / 60.0);
        let out = file.with_extension(format!("rune.{}.png", i + 1));
        let picture = paint(&mut rt, [size[0].round() as u32, size[1].round() as u32])?;
        std::fs::write(&out, picture)?;
        println!("{} first frame {first:?}", out.display());
    }
    Ok(())
}
