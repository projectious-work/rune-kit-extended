//! Letters that reach into the margin, and fonts that are made a little wider or narrower so that the
//! spaces of a line stay even. Written after the manual of pdfTeX and by trying the program out.

use crate::arith::{Glue, Scaled};
use crate::engine::Machine;
use crate::font::{EXPANSION, Expansion, Font, LEFT, RIGHT};
use crate::node::{Discretionary, FontId, GlueKind, KernKind, Node};
use crate::param::at;

/// What stands at the edge of a list.
enum Edge {
    /// Nothing that can be seen: what follows counts.
    Nothing,
    Sign(FontId, char),
    Ligature(FontId, char),
    /// Something that is no letter.
    Other,
}

/// What the letter at the edge of a line does there.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Margin {
    /// How far it goes into the margin.
    pub size: Scaled,
    /// How much less the fonts of the line may change when lines are chosen.
    pub lost: Scaled,
}

/// How much wider and narrower fonts can make something.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Flex {
    pub up: i64,
    pub down: i64,
}

fn edge(node: &Node, left: bool) -> Edge {
    match node {
        Node::Char(f, c) => Edge::Sign(*f, *c),
        Node::Ligature(l) => Edge::Ligature(l.font, l.sign),
        Node::Box(b) if !b.vertical => match edge_of(&b.list, left) {
            Edge::Nothing if b.list.is_empty() && (b.width, b.height, b.depth) != (0, 0, 0) => {
                Edge::Other
            }
            edge => edge,
        },
        Node::Discretionary(d) => match edge_of(&d.whole, left) {
            Edge::Nothing if !d.before.is_empty() || !d.after.is_empty() => Edge::Other,
            edge => edge,
        },
        Node::Kern(_, KernKind::Font) | Node::Kern(0, _) | Node::Math(0, _) => Edge::Nothing,
        Node::Glue(_, GlueKind::Nothing) => Edge::Nothing,
        Node::Glue(g, GlueKind::Param(_)) if *g == Glue::default() => Edge::Nothing,
        Node::Penalty(_) | Node::Mark(..) | Node::Insert(_) | Node::Adjust(_) => Edge::Nothing,
        Node::Whatsit(_) => Edge::Nothing,
        Node::Pdf(p) if p.size().is_none() => Edge::Nothing,
        _ => Edge::Other,
    }
}

/// Whether the letter at the edge of a line is looked for behind this node.
pub(crate) fn is_nothing(node: &Node) -> bool {
    matches!(edge(node, true), Edge::Nothing)
}

fn edge_of(list: &[Node], left: bool) -> Edge {
    let is_something = |e: &Edge| !matches!(e, Edge::Nothing);
    let mut edges = list.iter().map(|n| edge(n, left));
    let found = if left {
        edges.find(is_something)
    } else {
        edges.rfind(is_something)
    };
    found.unwrap_or(Edge::Nothing)
}

/// The share of a width that a font may grow by, for a letter with this factor.
fn flexed(width: Scaled, most: i32, own: i64) -> i64 {
    let most = i32::try_from(part(width, i64::from(most))).unwrap_or(0);
    part(most, own)
}

/// The part of `size` that `code` thousandths are.
fn part(size: Scaled, code: i64) -> i64 {
    let n = i64::from(size) * code;
    (n + 500 * n.signum()) / 1000
}

/// `n / 1000` as pdfTeX takes it for letters: it rounds sizes above zero and cuts off the others.
pub(crate) fn thousandths(n: i64) -> Scaled {
    let n = if n < 0 { n / 1000 } else { (n + 500) / 1000 };
    i32::try_from(n).unwrap_or(0)
}

impl Machine<'_> {
    fn margin_of(&self, edge: &Edge, left: bool) -> Margin {
        let (font, sign, joined) = match edge {
            Edge::Sign(font, sign) => (*font, *sign, false),
            Edge::Ligature(font, sign) => (*font, *sign, true),
            Edge::Nothing | Edge::Other => return Margin::default(),
        };
        let owner = self.owners.get(&font).copied().unwrap_or(font);
        let (font, owner) = (self.font(font), self.font(owner));
        let part_of_quad = |code: i32| thousandths(i64::from(font.param(6)) * i64::from(code));
        let code = |side| owner.code(side, sign);
        Margin {
            size: part_of_quad(code(if left { LEFT } else { RIGHT })),
            // An oddity of pdfTeX: it takes this from ligatures, and the left factor at both edges.
            lost: if joined && font.expansion.is_some() {
                part_of_quad(code(LEFT))
            } else {
                0
            },
        }
    }

    /// How far the first letter of a line goes into the margin. The line begins with `after` and goes
    /// on with the nodes from `from`.
    pub fn left_margin(&self, after: &[Node], nodes: &[Node], from: usize) -> Margin {
        let edge = match edge_of(after, true) {
            Edge::Nothing => edge_of(nodes.get(from..).unwrap_or(&[]), true),
            edge => edge,
        };
        self.margin_of(&edge, true)
    }

    /// The same for the last letter of a line that ends with the nodes up to `to` and `before`.
    pub fn right_margin(&self, nodes: &[Node], to: usize, before: &[Node]) -> Margin {
        // What a break adds counts by its very last part alone.
        let edge = match before.last() {
            Some(last) => edge(last, false),
            None => edge_of(nodes.get(..to).unwrap_or(&[]), false),
        };
        self.margin_of(&edge, false)
    }

    /// Lets the first and the last letter of a finished line go into the margins. The line breaks at
    /// the node `end`, which still belongs to it, or behind the last one. `added` says that the
    /// break put nodes before `end`.
    pub fn protrude(&self, list: &mut Vec<Node>, end: usize, added: bool) {
        let is_param =
            |n: &Node, index| matches!(n, Node::Glue(_, GlueKind::Param(i)) if *i == index);
        let mut end = end.min(list.len());
        if end > 0 && is_param(&list[end - 1], at::PARFILLSKIP) {
            end -= 1;
        }
        let start = usize::from(list.first().is_some_and(|n| is_param(n, at::LEFTSKIP)));
        let from = if added { end.saturating_sub(1) } else { start };
        let before = if added {
            &list[from.min(end)..end]
        } else {
            &[]
        };
        let right = self
            .right_margin(&list[start.min(end)..], end.saturating_sub(start), before)
            .size;
        let left = self.left_margin(&[], list, start).size;
        if right != 0 {
            list.insert(end, Node::Kern(-right, KernKind::Margin(false)));
        }
        if left != 0 {
            list.insert(start, Node::Kern(-left, KernKind::Margin(true)));
        }
    }

    /// How much a letter can change: its width times the bounds of its font and its own factor.
    fn flex_of_sign(&self, font: FontId, sign: char) -> Flex {
        let font = self.font(font);
        let Some(e) = &font.expansion else {
            return Flex::default();
        };
        let width = font.extent(sign).map_or(0, |e| e.width);
        let own = i64::from(font.code(EXPANSION, sign));
        let size = |most: i32| flexed(width, most, own);
        Flex {
            up: size(e.stretch),
            down: size(e.shrink),
        }
    }

    /// How much a list can change. `last` is the letter before it.
    pub fn flex(&self, list: &[Node], last: &mut Option<(FontId, char)>) -> Flex {
        let mut sum = Flex::default();
        for (i, node) in list.iter().enumerate() {
            let f = self.flex_of(node, list.get(i + 1), last);
            sum.up += f.up;
            sum.down += f.down;
        }
        sum
    }

    /// How much one node can change, before the node `next`.
    pub fn flex_of(
        &self,
        node: &Node,
        next: Option<&Node>,
        last: &mut Option<(FontId, char)>,
    ) -> Flex {
        match node {
            Node::Char(f, c) => {
                *last = Some((*f, *c));
                self.flex_of_sign(*f, *c)
            }
            Node::Ligature(l) => {
                *last = Some((l.font, l.sign));
                self.flex_of_sign(l.font, l.sign)
            }
            // In a formula, space can come between the kern and the letter it is for.
            Node::Kern(w, KernKind::Font)
                if matches!(next, Some(Node::Char(..) | Node::Ligature(_))) =>
            {
                self.flex_of_kern(*w, *last)
            }
            Node::Discretionary(d) => self.flex(&d.whole, last),
            _ => Flex::default(),
        }
    }

    /// Kerns keep their size in the end, but count here as in pdfTeX, with the factor of the letter
    /// before them.
    fn flex_of_kern(&self, width: Scaled, last: Option<(FontId, char)>) -> Flex {
        let Some((font, sign)) = last else {
            return Flex::default();
        };
        let Some(e) = self.font(font).expansion else {
            return Flex::default();
        };
        let own = i64::from(self.font(font).code(EXPANSION, sign));
        let size = |most: i32| flexed(width, most, own);
        Flex {
            up: size(e.stretch),
            down: size(e.shrink),
        }
    }

    /// The bounds of the fonts of a paragraph in steps; nothing if no font can change.
    pub fn flex_steps(&self, list: &[Node]) -> Option<(i64, i64)> {
        let font = |n: &Node| match n {
            Node::Char(f, _) => Some(*f),
            Node::Ligature(l) => Some(l.font),
            _ => None,
        };
        let mut fonts = list.iter().filter_map(font);
        let e = fonts.find_map(|f| self.font(f).expansion)?;
        let step = e.step.max(1);
        Some((i64::from(e.stretch / step), i64::from(e.shrink / step)))
    }

    /// Changes the fonts of a line that misses `excess` to its width, in thousandths `ratio` of what
    /// they can do.
    pub fn expand_fonts(&mut self, list: &mut [Node], ratio: f64) {
        for node in list {
            match node {
                Node::Char(f, c) => *f = self.expanded_font(*f, *c, ratio),
                Node::Ligature(l) => l.font = self.expanded_font(l.font, l.sign, ratio),
                Node::Discretionary(d) => {
                    let Discretionary {
                        before,
                        after,
                        whole,
                    } = &mut **d;
                    for part in [before, after, whole] {
                        self.expand_fonts(part, ratio);
                    }
                }
                _ => {}
            }
        }
    }

    /// The letter that a kern at the margin belongs to, and the size that the kern has for a font.
    fn margin_letter(&self, list: &[Node], at: usize) -> Option<(Edge, FontId, bool)> {
        let Node::Kern(_, KernKind::Margin(left)) = list.get(at)? else {
            return None;
        };
        let edge = if *left {
            edge_of(list.get(at + 1..)?, true)
        } else {
            edge_of(list.get(..at)?, false)
        };
        let (Edge::Sign(font, _) | Edge::Ligature(font, _)) = edge else {
            return None;
        };
        Some((edge, font, *left))
    }

    /// Where the widest or the narrowest font is shared with a copy that has other margins, the
    /// original counts their difference to what the line can change.
    pub fn add_margins(&self, list: &[Node], flex: &mut Flex) {
        for at in 0..list.len() {
            let Some((edge, font, left)) = self.margin_letter(list, at) else {
                continue;
            };
            let Some(e) = self.font(font).expansion else {
                continue;
            };
            let size = |wider: i32| {
                let font = *self.expanded.get(&(font, wider)).unwrap_or(&font);
                let edge = match edge {
                    Edge::Ligature(_, sign) => Edge::Ligature(font, sign),
                    Edge::Sign(_, sign) => Edge::Sign(font, sign),
                    Edge::Nothing | Edge::Other => Edge::Nothing,
                };
                i64::from(self.margin_of(&edge, left).size)
            };
            let now = size(0);
            flex.up += now - size(e.stretch);
            flex.down += now - size(-e.shrink);
        }
    }

    /// Gives the kerns at the margins the size that they have for the fonts of a changed line.
    pub fn renew_margins(&self, list: &mut [Node]) {
        for at in 0..list.len() {
            if let Some((edge, _, left)) = self.margin_letter(list, at) {
                let size = self.margin_of(&edge, left).size;
                if let Some(Node::Kern(w, _)) = list.get_mut(at) {
                    *w = -size;
                }
            }
        }
    }

    fn expanded_font(&mut self, id: FontId, sign: char, ratio: f64) -> FontId {
        let font = self.font(id);
        let Some(e) = font.expansion else {
            return id;
        };
        let most = if ratio > 0.0 { e.stretch } else { e.shrink };
        let step = e.step.max(1);
        let own = f64::from(font.code(EXPANSION, sign)) / 1000.0;
        // The original counts in thousandths.
        let ratio = (ratio.clamp(-1.0, 1.0) * 1000.0).round() / 1000.0;
        let wanted = ratio * f64::from(most) * own;
        #[expect(clippy::cast_possible_truncation, reason = "it is at most 1000")]
        let wider = (wanted.round() / f64::from(step)).round() as i32 * step;
        if wider == 0 {
            return id;
        }
        self.wider_font(id, wider)
    }

    /// The font that is this much wider. Copies of a font get those of the first one with the same file
    /// and size, where it has them: from then on they have the name and the margins of the copy, in
    /// lines that are already set as well.
    fn wider_font(&mut self, id: FontId, wider: i32) -> FontId {
        if let Some(found) = self.expanded.get(&(id, wider)) {
            return *found;
        }
        let first = self.first_like(id);
        // The original makes the widest and the narrowest font at once.
        let at_once = |e: &Expansion| wider == e.stretch || wider == -e.shrink;
        if first != id && self.font(first).expansion.as_ref().is_some_and(at_once) {
            self.wider_font(first, wider);
        }
        if let Some(found) = self.expanded.get(&(first, wider)).copied() {
            let cs = self.font(id).cs;
            self.fonts[usize::from(found)].cs = cs;
            self.owners.insert(found, id);
            self.expanded.insert((id, wider), found);
            return found;
        }
        let mut font = self.font(id).clone();
        font.widen(wider);
        let Ok(new) = u16::try_from(self.fonts.len()) else {
            return id;
        };
        if self.fonts.len() >= crate::fonts::MOST_FONTS {
            return id;
        }
        self.fonts.push(font);
        self.owners.insert(new, id);
        self.expanded.insert((id, wider), new);
        new
    }

    /// The first font with the same file and size.
    fn first_like(&self, id: FontId) -> FontId {
        let font = self.font(id);
        let same = |f: &Font| f.wider == 0 && f.size == font.size && f.name == font.name;
        let first = self.fonts.iter().position(same);
        first.and_then(|n| u16::try_from(n).ok()).unwrap_or(id)
    }

    /// Makes the widest and the narrowest font of a copy, which others may share.
    pub fn bounds_of_font(&mut self, id: FontId) {
        let bounds = self.font(id).expansion.filter(|e| e.auto);
        if let Some(e) = bounds.filter(|_| self.first_like(id) != id) {
            for wider in [e.stretch, -e.shrink] {
                if wider != 0 {
                    self.wider_font(id, wider);
                }
            }
        }
    }
}
