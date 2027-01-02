//! The drawing of a large network: lines and dots on one surface, and names where there is room.

use crate::view::tokens::Readable;
use rune::{Color, El, col, el, text};
use rune_kit::Kit;

use super::board::Board;
use crate::model::base::effort;
use crate::model::graph::Network;
use crate::view::render::{Mark, before_tip, marks};
use crate::view::tokens::{ArrowTip, ChartTokens, GraphTokens, caption, edged, measures};

/// The most links in view that get arrow heads, and the scale from which they do: before that the
/// heads would hide the dots.
const FEW: usize = 400;
const READABLE: f32 = 0.35;
/// The most nodes that keep dots of the full least size; those of more nodes are smaller.
const ROOMY: f32 = 300.0;
/// How much of its color a line keeps, so that the dots come first, and what does not stand out.
const QUIET: f32 = 0.4;
const ASIDE: f32 = 0.2;
/// The most names at once.
const NAMES: usize = 120;
/// How wide a letter is against the size of the font, about.
const LETTER: f32 = 0.6;

/// How the dots of a group look, so that color is not the only sign.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Disc,
    Square,
    Ring,
}

/// The color and the look of a group; a node without a group is a disc in the color of the lines.
fn look(group: Option<usize>, kit: &Kit) -> (Color, Look) {
    let Some(group) = group else {
        return (kit.ext::<GraphTokens>().edge, Look::Disc);
    };
    let series = kit.ext::<ChartTokens>().series;
    let look = [Look::Disc, Look::Square, Look::Ring][group / series.len() % 3];
    (series[group % series.len()], look)
}

fn dot(out: &mut Vec<Mark>, middle: [f32; 2], width: f32, (color, look): (Color, Look), kit: &Kit) {
    let place = |w: f32| [middle[0] - w / 2.0, middle[1] - w / 2.0, w, w];
    match look {
        Look::Disc => out.push(Mark::Filled(place(width), width / 2.0, color)),
        Look::Square => out.push(Mark::Filled(place(width), 0.0, color)),
        Look::Ring => {
            out.push(Mark::Filled(place(width), width / 2.0, color));
            let inner = width / 2.0;
            out.push(Mark::Filled(place(inner), inner / 2.0, kit.c.bg_base));
        }
    }
}

/// How wide a node shows: `own` is its width and that of the largest node, `least` the least width
/// among very many nodes and among few.
fn shown_width(own: [f32; 2], scale: f32, count: usize, least: [f32; 2]) -> f32 {
    let room = (ROOMY / count.max(1) as f32).sqrt().min(1.0);
    let least = (least[1] * room).max(least[0]);
    // Also where all of it is far away, a heavy node is larger than a light one.
    (own[0] * scale).max(least * (1.0 + own[0] / own[1] / 2.0))
}

/// The sign of a group beside its name.
pub(super) fn sign(group: usize, size: f32, kit: &Kit) -> El {
    let mut drawn = Vec::new();
    let middle = [size / 2.0, size / 2.0];
    dot(&mut drawn, middle, size, look(Some(group), kit), kit);
    el().size(size, size)
        .child(marks(format!("sign/{group}"), drawn))
}

/// Which cells of the pane something covers, so that names find a free place quickly.
struct Covered {
    cell: f32,
    columns: usize,
    cells: Vec<bool>,
}

impl Covered {
    fn new([w, h]: [f32; 2], cell: f32) -> Covered {
        let count = |v: f32| (v / cell).ceil().max(1.0) as usize;
        Covered {
            cell,
            columns: count(w),
            cells: vec![false; count(w) * count(h)],
        }
    }

    /// The cells that a box `[left, top, right, bottom]` touches.
    fn of(&self, [x0, y0, x1, y1]: [f32; 4]) -> impl Iterator<Item = usize> + use<> {
        let rows = self.cells.len() / self.columns;
        let columns = self.columns;
        let span = |low: f32, high: f32, most: usize| {
            let at = |v: f32| (v / self.cell).floor().max(0.0) as usize;
            // The end of the last cell is open.
            at(low).min(most)..(at(high) + 1).min(most)
        };
        let across = span(x0, x1, columns);
        span(y0, y1, rows).flat_map(move |row| across.clone().map(move |c| row * columns + c))
    }

    fn free(&self, place: [f32; 4]) -> bool {
        self.of(place).all(|at| !self.cells[at])
    }

    fn cover(&mut self, place: [f32; 4]) {
        for at in self.of(place) {
            self.cells[at] = true;
        }
    }
}

/// What the drawing is made from.
pub(super) struct Dots<'a> {
    pub(super) key: &'a str,
    pub(super) network: &'a Network,
    pub(super) board: &'a Board,
    pub(super) viewport: [f32; 2],
    pub(super) selected: Option<usize>,
    pub(super) hovered: Option<usize>,
    /// Whether every node keeps its color and name, also beside a selected one.
    pub(super) all_bright: bool,
    /// A node that the pointer holds, with the place of its middle.
    pub(super) held: Option<(usize, [f32; 2])>,
    /// The group that stands out.
    pub(super) group: Option<usize>,
    /// What the search found, while there is one.
    pub(super) found: Option<&'a [usize]>,
    /// The width of the largest node, more than nothing.
    pub(super) widest: f32,
    pub(super) kit: &'a Kit,
}

impl Dots<'_> {
    /// The nodes that stand out; `None` where all do.
    fn bright(&self) -> Option<Vec<bool>> {
        if self.all_bright {
            return None;
        }
        let mut bright = vec![false; self.network.nodes().len()];
        let mut mark = |at: usize| {
            if let Some(b) = bright.get_mut(at) {
                *b = true;
            }
        };
        if let Some(focus) = self.hovered.or(self.selected) {
            mark(focus);
            self.network
                .neighbours(focus)
                .iter()
                .copied()
                .for_each(&mut mark);
            self.selected.into_iter().for_each(&mut mark);
        } else if let Some(found) = self.found.filter(|f| !f.is_empty()) {
            found.iter().copied().for_each(&mut mark);
        } else {
            let group = self.group?;
            (0..self.network.nodes().len())
                .filter(|&at| self.network.group_of(at) == Some(group))
                .for_each(&mut mark);
        }
        Some(bright)
    }

    /// The middle of a node, or where the pointer holds it.
    fn middle(&self, at: usize) -> Option<[f32; 2]> {
        match self.held {
            Some((held, middle)) if held == at => Some(middle),
            _ => self.network.middle(at),
        }
    }

    /// The middle of a node in the pane and its width there.
    fn node(&self, at: usize) -> Option<([f32; 2], f32)> {
        let middle = self.board.place(self.middle(at)?);
        let shape = measures(self.kit);
        let least = [shape.shape.line_strong, shape.space.related];
        let count = self.network.nodes().len();
        let own = [self.network.width(at)?, self.widest];
        let width = shown_width(own, self.board.scale(), count, least);
        Some((middle, width))
    }

    /// Every node with its color, as boxes of the content, for the overview map.
    pub(super) fn all(&self) -> Vec<([f32; 4], Color)> {
        let bright = self.bright();
        (0..self.network.nodes().len())
            .filter_map(|at| {
                let [x, y] = self.middle(at)?;
                let w = self.network.width(at)?;
                let (color, _) = look(self.network.group_of(at), self.kit);
                let on = bright.as_ref().is_none_or(|b| b[at]);
                let color = if on { color } else { color.alpha(ASIDE) };
                Some(([x - w / 2.0, y - w / 2.0, w, w], color))
            })
            .collect()
    }

    /// The links in view: their number and their points in the pane.
    fn lines(&self) -> Vec<(usize, Vec<[f32; 2]>)> {
        let [w, h] = self.viewport;
        let within = |points: &[[f32; 2]]| {
            let side = |i: usize, far: f32| {
                points.iter().any(|p| p[i] >= 0.0) && points.iter().any(|p| p[i] <= far)
            };
            side(0, w) && side(1, h)
        };
        let links = self.network.links().iter().enumerate();
        links
            .filter(|(_, [a, b])| a != b)
            .filter_map(|(at, &[a, b])| {
                let mut points = Vec::with_capacity(2);
                points.push(self.board.place(self.middle(a)?));
                // A link of a node that moves leads directly.
                if !self.held.is_some_and(|(held, _)| held == a || held == b) {
                    points.extend(self.network.way(at).iter().map(|p| self.board.place(*p)));
                }
                points.push(self.board.place(self.middle(b)?));
                within(&points).then_some((at, points))
            })
            .collect()
    }

    fn links(&self, out: &mut Vec<Mark>, bright: Option<&[bool]>) {
        let layout = measures(self.kit);
        let tokens = self.kit.ext::<GraphTokens>();
        let focus = self.hovered.or(self.selected);
        let lines = self.lines();
        let many = lines.len() > FEW;
        let mut above = Vec::new();
        for (at, mut points) in lines {
            let [a, b] = self.network.links()[at];
            let touches = focus.is_some_and(|f| f == a || f == b);
            let aside = match focus {
                Some(_) => !touches,
                None => bright.is_some_and(|on| !on[a] || !on[b]),
            };
            let color = match (touches, aside, many) {
                (true, _, _) => tokens.highlight,
                (false, true, _) => tokens.edge.alpha(ASIDE),
                // Between nodes that the user asked for.
                (false, false, false) if bright.is_some() => tokens.edge,
                (false, false, _) => tokens.edge.alpha(QUIET),
            };
            let width = if touches {
                tokens.edge_strong
            } else if many {
                layout.shape.line
            } else {
                tokens.edge_width
            };
            let out = if touches { &mut above } else { &mut *out };
            if touches || (!many && self.board.scale() >= READABLE) {
                self.head(out, &mut points, b, ArrowTip::of(width), color);
            }
            match points.as_slice() {
                [from, to] => out.push(Mark::Line([*from, *to], width, color)),
                _ => out.push(Mark::Path(points, width, color)),
            }
        }
        out.append(&mut above);
    }

    /// The arrow head at the edge of the last node; the line ends there too.
    fn head(
        &self,
        out: &mut Vec<Mark>,
        points: &mut [[f32; 2]],
        to: usize,
        head: ArrowTip,
        color: Color,
    ) {
        let (Some((_, width)), [.., from, end]) = (self.node(to), points) else {
            return;
        };
        let (dx, dy) = (end[0] - from[0], end[1] - from[1]);
        let length = dx.hypot(dy);
        // Not longer than the dot is wide.
        let head = head.scaled((width / head.length).min(1.0));
        if length <= width / 2.0 + head.length {
            return;
        }
        let back = |by: f32| [end[0] - dx / length * by, end[1] - dy / length * by];
        let tip = back(width / 2.0);
        out.push(Mark::Head([*from, tip], head, color));
        *end = before_tip(*from, tip, head);
    }

    /// The elements of the drawing.
    pub(super) fn build(&self) -> Vec<El> {
        let layout = measures(self.kit);
        let tokens = self.kit.ext::<GraphTokens>();
        let bright = self.bright();
        let mut drawn = Vec::new();
        self.links(&mut drawn, bright.as_deref());
        let mut seen = Vec::new();
        for at in 0..self.network.nodes().len() {
            let Some((middle, width)) = self.node(at) else {
                continue;
            };
            let inside =
                |i: usize| middle[i] + width >= 0.0 && middle[i] - width <= self.viewport[i];
            if !inside(0) || !inside(1) {
                continue;
            }
            let on = bright.as_ref().is_none_or(|b| b[at]);
            let (color, look) = look(self.network.group_of(at), self.kit);
            let color = if on { color } else { color.alpha(ASIDE) };
            if self.selected == Some(at) || self.hovered == Some(at) {
                let ring = width + 4.0 * layout.shape.line_strong;
                let place = [middle[0] - ring / 2.0, middle[1] - ring / 2.0, ring, ring];
                drawn.push(Mark::Filled(place, ring / 2.0, tokens.highlight));
                let inner = width + 2.0 * layout.shape.line_strong;
                let place = [
                    middle[0] - inner / 2.0,
                    middle[1] - inner / 2.0,
                    inner,
                    inner,
                ];
                drawn.push(Mark::Filled(place, inner / 2.0, self.kit.c.bg_base));
            }
            dot(&mut drawn, middle, width, (color, look), self.kit);
            if on {
                seen.push((at, middle, width));
            }
        }
        let mut out = vec![marks(format!("{}/drawing", self.key), drawn)];
        out.extend(self.names(seen));
        out
    }

    /// The names of the nodes that matter most, below their dots, where no other name stands.
    fn names(&self, mut seen: Vec<(usize, [f32; 2], f32)>) -> Vec<El> {
        let layout = measures(self.kit);
        let tokens = self.kit.ext::<GraphTokens>();
        let font = caption(self.kit);
        let high = layout.icon.regular + layout.space.hairline;
        let most = layout.size.touch * 3.0;
        let first = |at: usize| self.selected == Some(at) || self.hovered == Some(at);
        seen.sort_by(|a, b| {
            let order = first(b.0).cmp(&first(a.0));
            order.then(b.2.total_cmp(&a.2)).then(a.0.cmp(&b.0))
        });
        let mut covered = Covered::new(self.viewport, layout.space.control);
        for (_, [x, y], width) in &seen {
            let half = width / 2.0;
            covered.cover([x - half, y - half, x + half, y + half]);
        }
        let mut out = Vec::new();
        for (at, [x, y], width) in seen {
            if out.len() >= NAMES {
                break;
            }
            let name = &*effort::name(self.network.nodes()[at].name());
            let wide = (name.chars().count() as f32 * font.size * LETTER).min(most);
            // Below its dot, or above it, clear of the cells of the dot.
            let clear = width / 2.0 + layout.space.control;
            let at_top = |top: f32| [x - wide / 2.0, top, x + wide / 2.0, top + high];
            let places = [y + clear, y - clear - high].map(at_top);
            let whole = |p: &[f32; 4]| p[0] >= 0.0 && p[2] <= self.viewport[0];
            let mut found = places.into_iter().filter(whole);
            let free = found.find(|place| covered.free(*place));
            let Some(place) = free.or(first(at).then_some(places[0])) else {
                continue;
            };
            let top = place[1];
            covered.cover(place);
            out.push(
                col()
                    .key(format!("{}/name/{at}", self.key))
                    .absolute(x - most / 2.0, top)
                    .w(most)
                    .items_center()
                    .a11y_hidden()
                    .child(edged(tokens.node_text, self.kit.c.bg_base, |ink| {
                        let name = text(name.to_owned()).readable_by(ink).font(font);
                        name.color(ink).truncate().min_w(0.0)
                    })),
            );
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::shown_width;

    #[test]
    fn nwl_030_nodes_stay_large_enough_to_see() {
        let show = |own: f32, scale, count| shown_width([own, 40.0], scale, count, [2.0, 8.0]);
        // Up to 300 nodes, however far away, and the heavier one larger.
        assert!(show(8.0, 0.05, 300) >= 8.0);
        assert!(show(40.0, 0.05, 300) > show(8.0, 0.05, 300));
        // Many nodes have smaller dots, but never lose them.
        assert!(show(8.0, 0.05, 2_500) < show(8.0, 0.05, 300));
        assert!(show(8.0, 0.05, 10_000) >= 2.0);
        // From near the natural size counts.
        assert!((show(40.0, 1.0, 120) - 40.0).abs() < 1e-3);
    }
}
