//! What shows only in part: masks, and items that are one picture together. Rune has no layers that
//! could be mixed, so that an area is cut into pieces that each show alike.

use std::cell::OnceCell;
use std::sync::Arc;

use rune_kit_extended_tex::drawing::{Group, Item, Mixing, Page, Paint, Shading};

use super::cut::Region;

/// The most items that are cut out of an earlier one of their group.
const MOST_COVERS: usize = 400;
/// The most parts of a mask.
const MOST_LAYERS: usize = 400;
/// How much shows of colours that would mix with those below them.
const INK: f32 = 0.6;

/// A piece of an area: how much of it shows, as a whole and from place to place. The light of the
/// colours of the shading says the latter.
#[derive(Clone)]
pub(super) struct Piece {
    pub region: Region,
    pub share: f32,
    pub shade: Option<Arc<Shading>>,
}

/// A part of a mask. Of several at a place, the first counts.
struct Layer {
    region: Region,
    bounds: [f64; 4],
    share: f32,
    shade: Option<Arc<Shading>>,
}

/// An area with the rectangle around it.
type Bounded = (Region, [f64; 4]);

/// The masks of a page, each prepared when an item needs it, and the areas of its items.
pub(super) struct Masks<'a> {
    page: &'a Page,
    layers: Vec<OnceCell<Vec<Layer>>>,
    areas: Vec<OnceCell<Option<Bounded>>>,
}

/// How light a colour looks, from 0 to 1.
pub(super) fn light([r, g, b]: [f32; 3]) -> f32 {
    0.3 * r + 0.59 * g + 0.11 * b
}

fn mean(shading: &Shading) -> f32 {
    let lights = shading.stops.iter().map(|s| light(s.1));
    #[expect(clippy::cast_precision_loss, reason = "there are few stops")]
    let count = shading.stops.len().max(1) as f32;
    lights.sum::<f32>() / count
}

fn apart(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] >= b[2] || b[0] >= a[2] || a[1] >= b[3] || b[1] >= a[3]
}

/// Whether nothing would be seen of a colour that mixes like this, and else how much of it.
fn of_mixing(mixing: Mixing, paint: &Paint) -> f32 {
    let Paint::Color(color) = paint else {
        // Colours that change from place to place are not calculated; those below show through.
        return if mixing == Mixing::Normal { 1.0 } else { INK };
    };
    let low = color.iter().copied().fold(1.0, f32::min);
    let high = color.iter().copied().fold(0.0, f32::max);
    match mixing {
        Mixing::Multiply | Mixing::Darken | Mixing::ColorBurn if low > 0.995 => 0.0,
        Mixing::Screen | Mixing::Lighten | Mixing::ColorDodge if high < 0.005 => 0.0,
        Mixing::Difference | Mixing::Exclusion if high < 0.005 => 0.0,
        Mixing::Hue | Mixing::Saturation | Mixing::Color if high - low < 0.005 => 0.0,
        _ => 1.0,
    }
}

impl<'a> Masks<'a> {
    pub fn new(page: &'a Page) -> Masks<'a> {
        Masks {
            page,
            layers: page.masks.iter().map(|_| OnceCell::new()).collect(),
            areas: page.items.iter().map(|_| OnceCell::new()).collect(),
        }
    }

    /// How an item mixes with what lies below, and the outermost group that says so.
    pub fn mixing(&self, item: &Item) -> (Mixing, Option<usize>) {
        let mut out = (item.mixing, None);
        for (n, group) in self.groups(item) {
            if group.mixing != Mixing::Normal {
                out = (group.mixing, Some(n));
            }
        }
        out
    }

    /// The groups to which an item belongs, the innermost first.
    pub fn groups(&self, item: &Item) -> impl Iterator<Item = (usize, &'a Group)> {
        let groups = &self.page.groups;
        let first = item.group.and_then(|g| Some((g, groups.get(g)?)));
        // An outer group stands before the ones in it, so that this comes to an end.
        std::iter::successors(first, |(n, group)| {
            let outer = group.within.filter(|w| w < n)?;
            Some((outer, groups.get(outer)?))
        })
    }

    /// Whether an item shows as it is.
    pub fn is_plain(&self, item: &Item) -> bool {
        item.mask.is_none() && item.group.is_none() && item.mixing == Mixing::Normal
    }

    /// How much shows of an item as a whole.
    pub fn alpha(&self, item: &Item) -> f32 {
        let own = item.alpha * of_mixing(item.mixing, &item.paint);
        let groups = self.groups(item);
        groups.fold(own, |a, (_, g)| {
            a * g.alpha * of_mixing(g.mixing, &item.paint)
        })
    }

    /// Cuts the item with this number into pieces. `area` gives the area of any item, cut by its
    /// clip.
    pub fn pieces(&self, number: usize, area: &dyn Fn(&Item) -> Option<Region>) -> Vec<Piece> {
        let item = &self.page.items[number];
        let Some((region, own)) = self.area(number, area) else {
            return Vec::new();
        };
        let mut region = region.clone();
        let mut covers = 0;
        for later in number + 1..self.page.items.len() {
            if item.group.is_none() || covers > MOST_COVERS || region.parts.is_empty() {
                break;
            }
            match self.covers(item, &self.page.items[later]) {
                None => break,
                Some(false) => continue,
                Some(true) => {}
            }
            if let Some((cover, bounds)) = self.area(later, area)
                && !apart(*own, *bounds)
            {
                covers += 1;
                region = region.without(cover).unwrap_or(region);
            }
        }
        let mut pieces = vec![Piece {
            region,
            share: self.alpha(item),
            shade: None,
        }];
        let masks = self.groups(item).map(|(_, g)| g.mask);
        for mask in std::iter::once(item.mask).chain(masks).flatten() {
            pieces = self.masked(pieces, mask, area);
        }
        pieces.retain(|p| !p.region.parts.is_empty() && p.share > 0.002);
        pieces
    }

    fn area(
        &self,
        number: usize,
        area: &dyn Fn(&Item) -> Option<Region>,
    ) -> Option<&(Region, [f64; 4])> {
        let found = self.areas[number].get_or_init(|| {
            let region = area(&self.page.items[number])?;
            let bounds = region.bounds()?;
            Some((region, bounds))
        });
        found.as_ref()
    }

    /// Whether a later item hides an earlier one before both show in part; nothing if they have
    /// nothing in common, as then no later one has either.
    fn covers(&self, item: &Item, later: &Item) -> Option<bool> {
        let common = self
            .groups(later)
            .map(|(n, _)| n)
            .find(|n| self.groups(item).any(|(m, _)| m == *n))?;
        let between = self.groups(later).take_while(|(n, _)| *n != common);
        let whole = |alpha: f32, mask: Option<usize>, mixing: Mixing| {
            alpha >= 1.0 && mask.is_none() && mixing == Mixing::Normal
        };
        let all = between.fold(true, |all, (_, g)| all && whole(g.alpha, g.mask, g.mixing));
        Some(all && whole(later.alpha, later.mask, later.mixing))
    }

    /// How much of a place shows through the masks of an item.
    pub fn share_at(
        &self,
        item: &Item,
        place: [f64; 2],
        area: &dyn Fn(&Item) -> Option<Region>,
    ) -> f32 {
        let [x, y] = place;
        let dot = Region {
            parts: vec![vec![
                [x - 0.01, y - 0.01],
                [x + 0.01, y - 0.01],
                [x + 0.01, y + 0.01],
                [x - 0.01, y + 0.01],
            ]],
            even_odd: false,
        };
        let mut pieces = vec![Piece {
            region: dot,
            share: 1.0,
            shade: None,
        }];
        let masks = self.groups(item).map(|(_, g)| g.mask);
        for mask in std::iter::once(item.mask).chain(masks).flatten() {
            pieces = self.masked(pieces, mask, area);
        }
        let piece = pieces.first();
        piece.map_or(0.0, |p| p.share * p.shade.as_ref().map_or(1.0, |s| mean(s)))
    }

    fn masked(
        &self,
        pieces: Vec<Piece>,
        mask: usize,
        area: &dyn Fn(&Item) -> Option<Region>,
    ) -> Vec<Piece> {
        let Some(layers) = self.layers.get(mask) else {
            return pieces;
        };
        let layers = layers.get_or_init(|| self.read(mask, area));
        let mut out = Vec::new();
        for piece in pieces {
            let mut rest = piece.region;
            for layer in layers {
                let Some(bounds) = rest.bounds() else { break };
                if apart(bounds, layer.bounds) {
                    continue;
                }
                let region = rest.within(&layer.region);
                if region.parts.is_empty() {
                    continue;
                }
                let (share, shade) = match (&piece.shade, &layer.shade) {
                    (shade, None) => (1.0, shade.clone()),
                    (None, shade) => (1.0, shade.clone()),
                    (Some(shade), Some(other)) => (mean(other), Some(shade.clone())),
                };
                out.push(Piece {
                    region,
                    share: piece.share * layer.share * share,
                    shade,
                });
                match rest.without(&layer.region) {
                    Some(left) => rest = left,
                    None => break,
                }
            }
        }
        out
    }

    fn read(&self, mask: usize, area: &dyn Fn(&Item) -> Option<Region>) -> Vec<Layer> {
        let mask = &self.page.masks[mask];
        let items = mask.items.iter().rev().take(MOST_LAYERS);
        let layer = |item: &Item| {
            let region = area(item)?;
            let alpha = self.alpha(item);
            let (share, shade) = match (&item.paint, mask.by_light) {
                (Paint::Color(c), true) => (light(*c), None),
                (Paint::Shading(s), true) => (1.0, Some(s.clone())),
                (_, false) => (1.0, None),
            };
            Some(Layer {
                bounds: region.bounds()?,
                region,
                share: share * alpha,
                shade,
            })
        };
        items.filter_map(layer).collect()
    }
}
