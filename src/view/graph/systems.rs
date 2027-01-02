//! The drawing of a topology: groups within groups, systems with their states and the lines between
//! them.

use crate::view::tokens::Readable;
use rune::{Color, El, Icon, TxHandler, col, el, icon, row, text};
use rune_kit::{Kit, glyphs};

use super::board::{Board, scaled, touch};
use super::editing_view::LEFT_BEHIND;
use super::topology::Pick;
use crate::model::base::effort;
use crate::model::graph::{BoxLine, BoxSizes, Boxes, Health, Topology};
use crate::view::messages::{GraphMessages, fill};
use crate::view::render::{Mark, before_tip, marks};
use crate::view::tokens::{ArrowTip, GraphTokens, Measures, caption, measures};

/// Below this scale the parts are plain boxes: a text could not be read.
const READABLE: f32 = 0.35;

/// The sizes of the boxes.
pub(super) fn sizes(kit: &Kit) -> BoxSizes {
    let layout = measures(kit);
    let system = [layout.size.touch * 4.5, layout.size.row * 2.0];
    BoxSizes {
        system,
        closed: [system[0] * 1.2, system[1]],
        title: layout.size.row.max(layout.target) + layout.space.control,
        inside: layout.space.group,
        gap: [layout.size.touch * 1.5, layout.space.group],
    }
}

/// The word for a state.
pub(super) fn word(health: Health, words: &GraphMessages) -> &str {
    match health {
        Health::Ok => &words.health_ok,
        Health::Unknown => &words.health_unknown,
        Health::Warning => &words.health_warning,
        Health::Failed => &words.health_failed,
    }
}

fn look(health: Health, kit: &Kit) -> (&'static Icon, Color) {
    match health {
        Health::Ok => (&glyphs::CIRCLE_CHECK, kit.c.success.icon),
        Health::Unknown => (&glyphs::EYE_OFF, kit.c.icon_muted),
        Health::Warning => (&glyphs::WARNING, kit.c.warning.icon),
        Health::Failed => (&glyphs::CIRCLE_X, kit.c.danger.icon),
    }
}

/// The sign for a state: its form tells it, and its color too.
pub(super) fn sign(health: Health, size: f32, kit: &Kit) -> El {
    let (glyph, color) = look(health, kit);
    icon(glyph, size).color(color)
}

/// What the drawing is made from.
pub(super) struct Systems<'a> {
    pub(super) key: &'a str,
    pub(super) topology: &'a Topology,
    pub(super) boxes: &'a Boxes,
    pub(super) sizes: BoxSizes,
    pub(super) folded: &'a [bool],
    pub(super) selected: Option<Pick>,
    pub(super) board: &'a Board,
    pub(super) viewport: [f32; 2],
    pub(super) words: &'a GraphMessages,
    /// A part in words.
    pub(super) say: &'a dyn Fn(usize) -> String,
    /// What the button of a group does; none for a story.
    pub(super) turn: Option<&'a dyn Fn(usize) -> TxHandler>,
    /// The part that the pointer holds.
    pub(super) held: Option<usize>,
    pub(super) kit: &'a Kit,
}

impl Systems<'_> {
    fn is_open(&self, at: usize) -> bool {
        self.topology.is_group(at) && self.topology.parts().below(at) > 0 && !self.folded[at]
    }

    /// Every system and closed group as a box of the content, for the overview map.
    pub(super) fn all(&self) -> Vec<([f32; 4], Color)> {
        let tokens = self.kit.ext::<GraphTokens>();
        let boxes = self.boxes.boxes().iter();
        let ends = boxes.filter(|(at, _)| !self.is_open(*at));
        ends.map(|&(at, place)| {
            let color = match self.topology.health(at) {
                _ if self.selected == Some(Pick::Part(at)) => tokens.highlight,
                Health::Ok => tokens.node_border,
                health => look(health, self.kit).1,
            };
            (place, color)
        })
        .collect()
    }

    /// The elements of the drawing: the boxes of open groups, the lines, and above them the rest.
    pub(super) fn build(&self) -> Vec<El> {
        let readable = self.board.scale() >= READABLE;
        let layout = measures(self.kit);
        let tokens = self.kit.ext::<GraphTokens>();
        let seen = self.board.visible();
        let (mut under, mut cards) = (Vec::new(), Vec::new());
        let mut plain = Vec::new();
        for &(at, place) in self.boxes.boxes() {
            let [x, y, w, h] = place;
            if !touch([x, y, x + w, y + h], seen) {
                continue;
            }
            let open = self.is_open(at);
            if readable && open {
                under.push(self.group(at, place, &layout, &tokens));
                // The buttons follow their groups, so that they come first when read aloud.
                let [from, _] = self.title_in(place, &layout);
                under.push(self.button(at, [x + from, y], &layout));
            } else if readable {
                cards.push(self.card(at, place, &layout, &tokens));
                if self.topology.is_group(at) && self.topology.parts().below(at) > 0 {
                    cards.push(self.button(at, [x, y], &layout));
                }
            } else {
                let (a, b) = (self.board.place([x, y]), self.board.place([x + w, y + h]));
                let (width, border) = self.edge(at, &layout, &tokens);
                let side = [b[0] - a[0], b[1] - a[1]].map(|v| v.max(layout.shape.line));
                let place = [a[0], a[1], side[0], side[1]];
                plain.push(if open {
                    Mark::Frame(place, width, border)
                } else {
                    Mark::Filled(place, 0.0, border)
                });
            }
        }
        let size = self.boxes.size();
        let (lines, names) = self.lines(&layout, &tokens, readable);
        let mut out = Vec::new();
        if readable {
            out.push(scaled(self.board, size, under));
        } else {
            out.push(marks(format!("{}/boxes", self.key), plain));
        }
        out.push(marks(format!("{}/drawing", self.key), lines));
        if readable {
            out.push(scaled(self.board, size, cards));
        }
        out.extend(names);
        out
    }

    /// The width and color of the outline of a part.
    fn edge(&self, at: usize, layout: &Measures, tokens: &GraphTokens) -> (f32, Color) {
        let health = self.topology.health(at);
        if self.selected == Some(Pick::Part(at)) {
            (layout.shape.line_strong, tokens.highlight)
        } else if health > Health::Unknown && !self.is_open(at) {
            (layout.shape.line, look(health, self.kit).1)
        } else {
            (layout.shape.line, tokens.node_border)
        }
    }

    fn part(&self, at: usize, [x, y, w, h]: [f32; 4], tokens: &GraphTokens) -> El {
        let tree = self.topology.parts();
        let layout = measures(self.kit);
        let (width, border) = self.edge(at, &layout, tokens);
        let part = col()
            .key(format!(
                "{}/node/{}",
                self.key,
                tree.items()[at].id().key_part()
            ))
            .role("treeitem")
            .label((self.say)(at))
            .level(u32::try_from(tree.level(at) + 1).unwrap_or(u32::MAX))
            .a11y_selected(self.selected == Some(Pick::Part(at)))
            .absolute(x, y)
            .size(w, h)
            .radius(layout.shape.control)
            .border(width, border);
        let holds = |held: usize| held == at || self.topology.holds(held, at);
        let part = if self.held.is_some_and(holds) {
            part.opacity(LEFT_BEHIND)
        } else {
            part
        };
        if tree.below(at) == 0 {
            part
        } else {
            part.expanded(!self.folded[at])
        }
    }

    fn name(&self, at: usize, tokens: &GraphTokens) -> El {
        text(effort::name(self.topology.parts().items()[at].name()))
            .readable(self.kit)
            .font(self.kit.ty.ui_medium)
            .color(tokens.node_text)
            .truncate()
            .min_w(0.0)
    }

    /// How many systems are not in order, each with the sign of its state.
    fn counts(&self, at: usize, layout: &Measures) -> El {
        let of = |health: Health| (health, self.topology.count(at, health));
        let bad = Health::ALL.map(of).into_iter();
        let bad = bad.filter(|(health, count)| health.is_problem() && *count > 0);
        let shown = bad.map(|(health, count)| {
            row()
                .items_center()
                .gap(layout.space.hairline)
                .child(sign(health, layout.icon.small, self.kit))
                .child(
                    text(count.to_string())
                        .readable(self.kit)
                        .font(caption(self.kit))
                        .color(self.kit.c.text_base),
                )
        });
        row()
            .items_center()
            .gap(layout.space.control)
            .children(shown.collect::<Vec<_>>())
    }

    /// The room that the button at the start of a title takes.
    fn button_size(layout: &Measures) -> f32 {
        layout.size.row.max(layout.target)
    }

    /// How far the title of an open group moves in from its left and right edge, so that it can be
    /// read where the pane shows only a part of the group.
    fn title_in(&self, [x, _, w, _]: [f32; 4], layout: &Measures) -> [f32; 2] {
        let [left, _, right, _] = self.board.visible();
        let most = (w - layout.size.touch * 4.0).max(0.0);
        let from = (left + layout.space.related - x).clamp(0.0, most);
        let to = (x + w - right).clamp(0.0, most - from);
        [from, to]
    }

    fn group(&self, at: usize, place: [f32; 4], layout: &Measures, tokens: &GraphTokens) -> El {
        let side = Systems::button_size(layout);
        let [from, to] = self.title_in(place, layout);
        let fill = if self.topology.parts().level(at).is_multiple_of(2) {
            tokens.group_bg
        } else {
            self.kit.c.bg_base
        };
        self.part(at, place, tokens).fill(fill).child(
            row()
                .items_center()
                .h(side)
                .w_full()
                .pl(from + side)
                .pr(to + layout.space.group)
                .gap(layout.space.group)
                .child(self.name(at, tokens).grow(1.0))
                .child(self.counts(at, layout)),
        )
    }

    fn card(&self, at: usize, place: [f32; 4], layout: &Measures, tokens: &GraphTokens) -> El {
        let tree = self.topology.parts();
        let health = self.topology.health(at);
        let detail = |words: String| {
            let words = text(words).readable(self.kit).font(caption(self.kit));
            words.color(self.kit.c.text_muted).truncate().min_w(0.0)
        };
        let card = self
            .part(at, place, tokens)
            .fill(tokens.node_bg)
            .justify_center()
            .gap(layout.space.hairline)
            .pr(layout.space.group);
        if self.topology.is_group(at) {
            let count: usize = Health::ALL.map(|h| self.topology.count(at, h)).iter().sum();
            let count = fill(&self.words.system_count, &[("count", &count.to_string())]);
            let card = if tree.below(at) == 0 {
                card.pl(layout.space.group)
            } else {
                card.pl(Systems::button_size(layout))
            };
            return card.child(self.name(at, tokens)).child(
                row()
                    .items_center()
                    .gap(layout.space.group)
                    .child(detail(count))
                    .child(self.counts(at, layout)),
            );
        }
        let state = word(health, self.words).to_owned();
        let under = match tree.items()[at].second_line() {
            Some(more) if health == Health::Ok => more.to_owned(),
            Some(more) => format!("{state} · {more}"),
            None => state,
        };
        card.pl(layout.space.group).child(
            row()
                .items_center()
                .gap(layout.space.control)
                .min_w(0.0)
                .child(sign(health, layout.icon.regular, self.kit))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(layout.space.hairline)
                        .child(self.name(at, tokens))
                        .child(detail(under)),
                ),
        )
    }

    /// The button at the start of the title of a group.
    fn button(&self, at: usize, [x, y]: [f32; 2], layout: &Measures) -> El {
        let item = &self.topology.parts().items()[at];
        let folded = self.folded[at];
        let count = self.topology.parts().below(at).to_string();
        let said = if folded {
            let with = [("count", count.as_str()), ("name", item.name())];
            fill(&self.words.tree_show, &with)
        } else {
            fill(&self.words.tree_hide, &[("name", item.name())])
        };
        let glyph = if folded {
            &glyphs::CHEVRON_RIGHT
        } else {
            &glyphs::CHEVRON_DOWN
        };
        let side = Systems::button_size(layout);
        // In the middle of a closed group, whose card is higher than its title.
        let down = if folded {
            (self.sizes.closed[1] - side) / 2.0
        } else {
            0.0
        };
        let button = el()
            .key(format!("{}/fold/{}", self.key, item.id().key_part()))
            .role("button")
            .label(said)
            .absolute(x, y + down)
            .size(side, side)
            .items_center()
            .justify_center()
            .child(icon(glyph, layout.icon.regular).color(self.kit.c.text_base));
        match self.turn {
            Some(turn) => button.on_press(turn(at)).focusable(false),
            None => button,
        }
    }

    /// Whether a line stands out: it is selected, or an end of it is.
    fn stands_out(&self, line: &BoxLine) -> bool {
        match self.selected {
            Some(Pick::Link(at)) => line.connections.contains(&at),
            Some(Pick::Part(at)) => {
                let near = |end: &usize| *end == at || self.topology.holds(at, *end);
                line.ends.iter().any(near)
            }
            None => false,
        }
    }

    /// The lines, those that stand out above the others, and in the middle of each one that is not in
    /// order the sign of its state. The selected connection has its name.
    fn lines(
        &self,
        layout: &Measures,
        tokens: &GraphTokens,
        readable: bool,
    ) -> (Vec<Mark>, Vec<El>) {
        let (mut quiet, mut wrong, mut loud) = (Vec::new(), Vec::new(), Vec::new());
        let mut names = Vec::new();
        let [w, h] = self.viewport;
        for line in self.boxes.lines() {
            let mut points: Vec<_> = line.points.iter().map(|p| self.board.place(*p)).collect();
            let far = |i: usize, most: bool| {
                let values = points.iter().map(|p| p[i]);
                if most {
                    values.fold(f32::MIN, f32::max)
                } else {
                    values.fold(f32::MAX, f32::min)
                }
            };
            let around = [far(0, false), far(1, false), far(0, true), far(1, true)];
            if !touch(around, [0.0, 0.0, w, h]) {
                continue;
            }
            let on = self.stands_out(line);
            let bad = line.health > Health::Unknown;
            let color = match line.health {
                _ if on => tokens.highlight,
                health if bad => look(health, self.kit).1,
                _ => tokens.edge,
            };
            let width = if on || bad {
                tokens.edge_strong
            } else {
                tokens.edge_width
            };
            if readable && (bad || on) {
                names.extend(self.badge(line, &points, on, layout));
            }
            // What is wrong lies above what works, and the selection above both.
            let out = if on {
                &mut loud
            } else if bad {
                &mut wrong
            } else {
                &mut quiet
            };
            if readable && let [.., before, last] = points.as_mut_slice() {
                let tip = ArrowTip::of(width).scaled(self.board.scale().clamp(0.5, 1.0));
                out.push(Mark::Head([*before, *last], tip, color));
                *last = before_tip(*before, *last, tip);
            }
            out.push(Mark::Path(points, width, color));
        }
        quiet.append(&mut wrong);
        quiet.append(&mut loud);
        (quiet, names)
    }

    /// What stands in the middle of a line: the sign of its state, and its name if it is selected.
    fn badge(
        &self,
        line: &BoxLine,
        points: &[[f32; 2]],
        on: bool,
        layout: &Measures,
    ) -> Option<El> {
        let links = self.topology.connections();
        // The list names all connections of a system; here their names would cover each other.
        let name = match self.selected {
            Some(Pick::Link(at)) if on => links[at].title(),
            _ => None,
        };
        let bad = line.health.is_problem();
        if name.is_none() && !bad {
            return None;
        }
        let [x, y] = middle(points)?;
        // Wide enough for a short name; the badge stands in the middle of it.
        let room = [layout.size.touch * 4.0, layout.size.touch];
        let badge = row()
            .items_center()
            .gap(layout.space.hairline)
            .px(layout.space.control)
            .radius(layout.shape.control)
            .fill(self.kit.c.bg_base)
            .children(bad.then(|| sign(line.health, layout.icon.small, self.kit)))
            .children(name.map(|name| {
                let name = text(effort::name(name))
                    .readable(self.kit)
                    .font(caption(self.kit));
                name.color(self.kit.c.text_base).truncate().min_w(0.0)
            }));
        Some(
            row()
                .absolute(x - room[0] / 2.0, y - room[1] / 2.0)
                .size(room[0], room[1])
                .items_center()
                .justify_center()
                .a11y_hidden()
                .child(badge),
        )
    }
}

/// The point halfway along a line.
fn middle(points: &[[f32; 2]]) -> Option<[f32; 2]> {
    let long = |p: &[[f32; 2]]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
    let mut left = points.windows(2).map(long).sum::<f32>() / 2.0;
    for pair in points.windows(2) {
        let part = long(pair);
        if part >= left && part > 0.0 {
            let t = left / part;
            let [a, b] = [pair[0], pair[1]];
            return Some([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
        left -= part;
    }
    points.first().copied()
}
