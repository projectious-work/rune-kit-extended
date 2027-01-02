//! The drawing of a tree diagram: cards, the lines between them and the buttons that open and close.

use crate::view::tokens::Readable;
use rune::{Color, El, TxHandler, col, el, icon, row, text};
use rune_kit::{Kit, glyphs};

use super::board::{Board, scaled, touch};
use super::editing_view::LEFT_BEHIND;
use crate::model::base::Id;
use crate::model::base::effort;
use crate::model::graph::{Direction, Tree, TreePlaces};
use crate::view::messages::{GraphMessages, fill};
use crate::view::render::{Mark, marks};
use crate::view::tokens::{GraphTokens, Measures, caption, measures};

/// Below this scale cards are plain boxes: a text could not be read.
const READABLE: f32 = 0.35;

/// The size of a card where the host gives none.
pub(super) fn card_size(kit: &Kit) -> [f32; 2] {
    let size = measures(kit).size;
    [size.touch * 4.5, size.row * 2.0]
}

/// The room between two cards: across the levels, and along them for the lines and buttons.
pub(super) fn gap(direction: Direction, kit: &Kit) -> [f32; 2] {
    let layout = measures(kit);
    let mut gap = [layout.space.group; 2];
    gap[direction.along()] = match direction {
        Direction::Down => layout.size.row * 2.0 + layout.space.group,
        // The buttons stand in the gap.
        Direction::Right => layout.size.row.max(layout.target) * 3.0,
    };
    gap
}

/// What the drawing is made from.
pub(super) struct Branches<'a> {
    pub(super) key: &'a str,
    pub(super) tree: &'a Tree,
    pub(super) places: &'a TreePlaces,
    pub(super) card: [f32; 2],
    pub(super) direction: Direction,
    pub(super) folded: &'a [bool],
    pub(super) selected: Option<usize>,
    pub(super) board: &'a Board,
    pub(super) viewport: [f32; 2],
    pub(super) words: &'a GraphMessages,
    /// An entry in words.
    pub(super) say: &'a dyn Fn(usize) -> String,
    /// What the host puts on a card.
    pub(super) content: Option<&'a dyn Fn(&Id) -> El>,
    /// What the button of a card does; none for a story.
    pub(super) turn: Option<&'a dyn Fn(usize) -> TxHandler>,
    /// The entry that the pointer holds.
    pub(super) held: Option<usize>,
    pub(super) kit: &'a Kit,
}

impl Branches<'_> {
    /// Every card as a box of the content, for the overview map.
    pub(super) fn all(&self) -> impl ExactSizeIterator<Item = ([f32; 4], Color)> {
        let tokens = self.kit.ext::<GraphTokens>().into_owned();
        self.places.cards().iter().map(move |&(at, [x, y])| {
            let color = if self.selected == Some(at) {
                tokens.highlight
            } else {
                tokens.node_border
            };
            ([x, y, self.card[0], self.card[1]], color)
        })
    }

    /// The entries from the selected one up to the top.
    fn path(&self) -> Vec<bool> {
        let mut path = vec![false; self.tree.items().len()];
        let mut above = self.selected;
        while let Some(at) = above {
            path[at] = true;
            above = self.tree.parent(at);
        }
        path
    }

    /// The elements of the drawing.
    pub(super) fn build(&self) -> Vec<El> {
        let readable = self.board.scale() >= READABLE;
        let layout = measures(self.kit);
        let tokens = self.kit.ext::<GraphTokens>();
        let path = self.path();
        let mut drawn = Vec::new();
        self.lines(&path, &mut drawn);
        let [x0, y0, x1, y1] = self.board.visible();
        // The button stands below or beside its card.
        let room = layout.size.touch;
        let seen = [x0 - room, y0 - room, x1 + room, y1 + room];
        let mut cards = Vec::new();
        for &(at, place) in self.places.cards() {
            let far = [place[0] + self.card[0], place[1] + self.card[1]];
            if !touch([place[0], place[1], far[0], far[1]], seen) {
                continue;
            }
            if readable {
                cards.push(self.card(at, place, &layout, &tokens));
                cards.extend(self.button(at, place, &layout));
                continue;
            }
            let [a, b] = [self.board.place(place), self.board.place(far)];
            let color = if self.selected == Some(at) {
                tokens.highlight
            } else {
                tokens.node_border
            };
            let side = [b[0] - a[0], b[1] - a[1]].map(|v| v.max(layout.shape.line));
            drawn.push(Mark::Filled([a[0], a[1], side[0], side[1]], 0.0, color));
        }
        let mut out = vec![marks(format!("{}/drawing", self.key), drawn)];
        if readable {
            out.push(scaled(self.board, self.places.size(), cards));
        }
        out
    }

    /// From each card one line to the middle of the gap, from there one along all cards below, and
    /// one to each of them.
    fn lines(&self, path: &[bool], out: &mut Vec<Mark>) {
        let tokens = self.kit.ext::<GraphTokens>();
        let (along, across) = (self.direction.along(), 1 - self.direction.along());
        let mut of = vec![None; self.tree.items().len()];
        for &(at, place) in self.places.cards() {
            of[at] = Some(place);
        }
        let [w, h] = self.viewport;
        let mut above = Vec::new();
        for &(at, place) in self.places.cards() {
            let below = self.tree.children(at).iter();
            let below: Vec<_> = below.filter_map(|&c| Some((c, of[c]?))).collect();
            let (Some((_, first)), Some((_, last))) = (below.first(), below.last()) else {
                continue;
            };
            let edge = place[along] + self.card[along];
            // Beside the cards the line along them runs clear of the buttons of their neighbours.
            let share = [0.8, 0.5][along];
            let half = edge + (first[along] - edge) * share;
            let middle = |p: &[f32; 2]| p[across] + self.card[across] / 2.0;
            let mut line = |from: [f32; 2], to: [f32; 2], on: bool| {
                let point = |[a, c]: [f32; 2]| {
                    let mut p = [0.0; 2];
                    p[along] = a;
                    p[across] = c;
                    self.board.place(p)
                };
                let (a, b) = (point(from), point(to));
                let whole = [
                    a[0].min(b[0]),
                    a[1].min(b[1]),
                    a[0].max(b[0]),
                    a[1].max(b[1]),
                ];
                if !touch(whole, [0.0, 0.0, w, h]) {
                    return;
                }
                if on {
                    let width = tokens.edge_strong;
                    above.push(Mark::Path(vec![a, b], width, tokens.highlight));
                } else {
                    out.push(Mark::Path(vec![a, b], tokens.edge_width, tokens.edge));
                }
            };
            line([edge, middle(&place)], [half, middle(&place)], false);
            line([half, middle(first)], [half, middle(last)], false);
            for (child, to) in &below {
                line([half, middle(to)], [to[along], middle(to)], false);
                if path[*child] {
                    line([edge, middle(&place)], [half, middle(&place)], true);
                    line([half, middle(&place)], [half, middle(to)], true);
                    line([half, middle(to)], [to[along], middle(to)], true);
                }
            }
        }
        out.append(&mut above);
    }

    /// Whether the pointer holds an entry or one above it.
    fn is_held(&self, at: usize) -> bool {
        let up = std::iter::successors(Some(at), |at| self.tree.parent(*at));
        self.held.is_some() && up.into_iter().any(|at| self.held == Some(at))
    }

    fn card(&self, at: usize, [x, y]: [f32; 2], layout: &Measures, tokens: &GraphTokens) -> El {
        let item = &self.tree.items()[at];
        let selected = self.selected == Some(at);
        let (width, border) = if selected {
            (layout.shape.line_strong, tokens.highlight)
        } else {
            (layout.shape.line, tokens.node_border)
        };
        let inside = match self.content {
            Some(content) => vec![content(item.id())],
            None => {
                let name = text(effort::name(item.name()))
                    .readable(self.kit)
                    .font(self.kit.ty.ui_medium);
                let name = name.color(tokens.node_text).truncate().min_w(0.0);
                let detail = item.second_line().map(|detail| {
                    let detail = text(effort::name(detail))
                        .readable(self.kit)
                        .font(caption(self.kit));
                    detail.color(self.kit.c.text_muted).truncate().min_w(0.0)
                });
                std::iter::once(name).chain(detail).collect()
            }
        };
        let card = col()
            .key(format!("{}/node/{}", self.key, item.id().key_part()))
            .role("treeitem")
            .label((self.say)(at))
            .level(u32::try_from(self.tree.level(at) + 1).unwrap_or(u32::MAX))
            .a11y_selected(selected)
            .absolute(x, y)
            .size(self.card[0], self.card[1])
            .justify_center()
            .gap(layout.space.hairline)
            .px(layout.space.group)
            .radius(layout.shape.control)
            .fill(tokens.node_bg)
            .border(width, border)
            .children(inside);
        let card = if self.is_held(at) {
            card.opacity(LEFT_BEHIND)
        } else {
            card
        };
        if self.tree.below(at) == 0 {
            card
        } else {
            card.expanded(!self.folded[at])
        }
    }

    /// The button on the side of a card where those below it stand.
    fn button(&self, at: usize, place: [f32; 2], layout: &Measures) -> Option<El> {
        let count = self.tree.below(at);
        if count == 0 {
            return None;
        }
        let name = self.tree.items()[at].name();
        let folded = self.folded[at];
        let count = count.to_string();
        let said = if folded {
            fill(&self.words.tree_show, &[("count", &count), ("name", name)])
        } else {
            fill(&self.words.tree_hide, &[("name", name)])
        };
        let tokens = self.kit.ext::<GraphTokens>();
        let along = self.direction.along();
        let high = layout.size.row.max(layout.target);
        let size = [high * 2.0, high];
        let mut corner = [0.0; 2];
        corner[along] = place[along] + self.card[along] - size[along] / 2.0;
        corner[1 - along] = place[1 - along] + (self.card[1 - along] - size[1 - along]) / 2.0;
        if along == 0 {
            // Beside the text of the card, not over it.
            corner[0] = place[0] + self.card[0];
        }
        let sign = if folded {
            &glyphs::PLUS
        } else {
            &glyphs::MINUS
        };
        let mut pill = row()
            .items_center()
            .justify_center()
            .gap(layout.space.hairline)
            .h(layout.icon.regular + 2.0 * layout.space.hairline)
            .px(layout.space.control)
            .radius(layout.shape.full)
            .fill(self.kit.c.bg_base)
            .border(layout.shape.line, tokens.node_border)
            .child(icon(sign, layout.icon.small).color(self.kit.c.text_base));
        if folded {
            let count = text(count).readable(self.kit).font(caption(self.kit));
            pill = pill.child(count.color(self.kit.c.text_base).single_line());
        }
        let id = self.tree.items()[at].id().key_part();
        let button = el()
            .key(format!("{}/fold/{id}", self.key))
            .role("button")
            .selection_enabled(false)
            .label(said)
            .absolute(corner[0], corner[1])
            .size(size[0], size[1])
            .items_center()
            .justify_center()
            .child(pill);
        Some(match self.turn {
            Some(turn) => button.on_press(turn(at)).focusable(false),
            None => button,
        })
    }
}
