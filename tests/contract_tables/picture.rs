//! What the window paints, one pixel for a point, for what no element says: where a text stands in
//! its cell, and whether something is drawn there at all.

use std::collections::{BTreeSet, HashMap};

use rune_kit_extended::rune::Runtime;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};

pub struct Picture {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

/// A rectangle as whole pixels: left, top, right and bottom.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn whole([left, top, width, height]: [f32; 4]) -> [u32; 4] {
    [left, top, left + width, top + height].map(|one| one.max(0.0).round() as u32)
}

/// The distance of two colors in the channel where they differ most.
pub fn distance(a: [u8; 3], b: [u8; 3]) -> u8 {
    let all = a.iter().zip(b).map(|(a, b)| a.abs_diff(b));
    all.max().unwrap_or(0)
}

impl Picture {
    /// The window has to have been opened with one pixel for a point.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn of<A: 'static>(rt: &mut Runtime<A>, size: (f32, f32)) -> Self {
        let (width, height) = (size.0 as u32, size.1 as u32);
        let mut painter = CpuPainter::new(1);
        let _ = painter.fill_masks(&mut rt.text.atlas);
        let scene = Scene::new(
            &rt.instances,
            &rt.text.atlas,
            &rt.images,
            (width, height),
            rt.clear_color(),
        )
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
        let mut pixels = vec![0_u8; (width * height * 4) as usize];
        let _ = painter.paint(&scene, &mut Target::new(&mut pixels, width, height));
        Self {
            width,
            height,
            pixels,
        }
    }

    fn at(&self, x: u32, y: u32) -> [u8; 3] {
        let at = ((y * self.width + x) * 4) as usize;
        [self.pixels[at + 2], self.pixels[at + 1], self.pixels[at]]
    }

    fn places(&self, rect: [f32; 4]) -> impl Iterator<Item = (u32, u32)> {
        let [left, top, right, bottom] = whole(rect);
        let (right, bottom) = (right.min(self.width), bottom.min(self.height));
        (top..bottom).flat_map(move |y| (left..right).map(move |x| (x, y)))
    }

    /// The color that most of this rectangle has.
    pub fn ground(&self, rect: [f32; 4]) -> [u8; 3] {
        let mut all: HashMap<[u8; 3], usize> = HashMap::new();
        for (x, y) in self.places(rect) {
            *all.entry(self.at(x, y)).or_default() += 1;
        }
        let most = all
            .into_iter()
            .max_by_key(|(color, count)| (*count, *color));
        most.map_or([0; 3], |(color, _)| color)
    }

    /// Where the first and the last column of pixels stand that are not ground.
    #[allow(clippy::cast_precision_loss)]
    pub fn ink(&self, rect: [f32; 4]) -> Option<(f32, f32)> {
        let ground = self.ground(rect);
        let drawn = self
            .places(rect)
            .filter(|(x, y)| distance(self.at(*x, *y), ground) > 40)
            .map(|(x, _)| x);
        let all: Vec<_> = drawn.collect();
        Some((*all.iter().min()? as f32, *all.iter().max()? as f32 + 1.0))
    }

    /// How far the color that differs most from `ground` is from it.
    pub fn strongest(&self, rect: [f32; 4], ground: [u8; 3]) -> u8 {
        let all = self
            .places(rect)
            .map(|(x, y)| distance(self.at(x, y), ground));
        all.max().unwrap_or(0)
    }

    /// The color that differs most from `ground`.
    pub fn strongest_color(&self, rect: [f32; 4], ground: [u8; 3]) -> [u8; 3] {
        let all = self.places(rect).map(|(x, y)| self.at(x, y));
        all.max_by_key(|color| (distance(*color, ground), *color))
            .unwrap_or(ground)
    }

    /// All colors of this rectangle.
    pub fn colors(&self, rect: [f32; 4]) -> BTreeSet<[u8; 3]> {
        self.places(rect).map(|(x, y)| self.at(x, y)).collect()
    }

    /// The part of the pixels, from 0 to 1, that differ from `other` in this rectangle.
    #[allow(clippy::cast_precision_loss)]
    pub fn differs(&self, other: &Self, rect: [f32; 4]) -> f32 {
        let places: Vec<_> = self.places(rect).collect();
        let changed = places
            .iter()
            .filter(|(x, y)| distance(self.at(*x, *y), other.at(*x, *y)) > 6);
        changed.count() as f32 / places.len().max(1) as f32
    }
}
