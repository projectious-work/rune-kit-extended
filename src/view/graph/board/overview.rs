//! The overview map of a board, and the line of buttons with its switch.

use std::rc::Rc;

use rune::{Color, Cursor, El, Icon, Phase, Tx, el};
use rune_kit::Kit;

use super::super::pane::{self, Move};
use super::{Board, Reach};
use crate::model::base::Id;
use crate::view::messages::GraphMessages;
use crate::view::patterns::{Act, FoldedLine, ToolItem};
use crate::view::render::{Mark, marks};
use crate::view::tokens::{GraphTokens, measures};

/// A pane with a small map in its corner.
static MAP: Icon = Icon {
    name: "graph-overview-map",
    view: 16.0,
    body: r#"<g stroke="currentColor" fill="none" stroke-width="1.3" stroke-linejoin="round"><rect x="1.8" y="2.8" width="12.4" height="10.4" rx="1.6"/><rect x="8" y="7.6" width="4" height="3.4" rx="0.5" fill="currentColor"/></g>"#,
};

/// The most nodes that the overview map draws.
const OVERVIEW: usize = 2_000;

impl Board {
    /// Brings a point of the content to the middle of the pane.
    fn center(&mut self, at: [f32; 2], tx: &mut Tx) {
        self.take(tx);
        let viewport = self.zoom.geom().viewport;
        let here = self.place(at);
        let delta = [0, 1].map(|i| viewport[i] / 2.0 - here[i]);
        self.pan(delta, tx);
    }

    /// Whether the overview map shows in this build.
    pub(in crate::view::graph) fn overview_shows(&self, kit: &Kit) -> bool {
        let room = self.zoom.geom().viewport[0] >= measures(kit).size.touch * 12.0;
        // Whether something lies outside; rounding must not count.
        let [_, _, w, h] = self.zoom.content_rect();
        let [across, down] = self.zoom.geom().viewport;
        self.overview.unwrap_or(room && (w > across || h > down))
    }

    /// Shows the overview map, hides it, or leaves it to the room and the scale.
    pub(in crate::view::graph) fn set_overview(&mut self, shows: Option<bool>) {
        self.overview = shows;
    }
}

/// The buttons that zoom and the switch of the overview map.
pub(in crate::view::graph) fn bar<S: 'static>(
    key: &str,
    board: &Board,
    reach: &Reach<S>,
    kit: &Kit,
) -> FoldedLine<S> {
    let shows = board.overview_shows(kit);
    let press = |step: Move| -> Act<S> {
        let reach = Rc::clone(reach);
        Rc::new(move |s: &mut S, tx: &mut Tx| reach(s).step(step, tx))
    };
    let (own, turns) = (Rc::clone(reach), Rc::clone(reach));
    let line = pane::toolbar(key, kit, move |s: &mut S| &mut own(s).tools);
    pane::zooms(line, board.scale(), kit, &press).tool(
        overview_tool(shows, kit),
        Rc::new(move |s: &mut S, tx: &mut Tx| {
            turns(s).set_overview(Some(!shows));
            tx.instant();
        }),
    )
}

/// The switch of the overview map.
pub(in crate::view::graph) fn overview_tool(shows: bool, kit: &Kit) -> ToolItem {
    let words = kit.ext::<GraphMessages>();
    ToolItem::switch(Id::new("overview-toggle"), words.overview.clone(), shows).icon_only(&MAP)
}

/// The overview map of a board: the nodes as small boxes, and what the pane shows of them. A press or
/// drag moves the pane there.
pub(in crate::view::graph) fn overview<S: 'static>(
    key: &str,
    board: &Board,
    content: [f32; 2],
    nodes: impl ExactSizeIterator<Item = ([f32; 4], Color)>,
    reach: &Reach<S>,
    kit: &Kit,
) -> El {
    let look = Overview {
        viewport: board.zoom.geom().viewport,
        visible: board.visible(),
        content: {
            let [left, top] = board.origin.get();
            [left, top, content[0], content[1]]
        },
    };
    let reach = Rc::clone(reach);
    let center = move |s: &mut S, at, tx: &mut Tx| reach(s).center(at, tx);
    overview_map(key, look, nodes, center, kit)
}

/// What an overview map is made from.
#[derive(Clone, Copy, Debug)]
pub(in crate::view::graph) struct Overview {
    /// The size of the pane.
    pub(in crate::view::graph) viewport: [f32; 2],
    /// What the pane shows, as `[left, top, right, bottom]` of the content.
    pub(in crate::view::graph) visible: [f32; 4],
    /// All of the content, as `[left, top, width, height]`.
    pub(in crate::view::graph) content: [f32; 4],
}

/// The overview map; `center` brings a point of the content to the middle of the pane.
pub(in crate::view::graph) fn overview_map<S: 'static>(
    key: &str,
    look: Overview,
    nodes: impl ExactSizeIterator<Item = ([f32; 4], Color)>,
    center: impl Fn(&mut S, [f32; 2], &mut Tx) + 'static,
    kit: &Kit,
) -> El {
    let layout = measures(kit);
    let viewport = look.viewport;
    let (tokens, touch) = (kit.ext::<GraphTokens>(), layout.size.touch);
    let most = [
        (touch * 4.0).min(viewport[0] / 2.0),
        (touch * 3.0).min(viewport[1] / 2.0),
    ];
    let [left, top, w, h] = look.content;
    let content = [w, h].map(|v| v.max(1.0));
    let scale = (most[0] / content[0]).min(most[1] / content[1]);
    let size = content.map(|v| (v * scale).max(layout.size.row));
    let least = layout.shape.line;
    let every = nodes.len().div_ceil(OVERVIEW).max(1);
    let mut drawn: Vec<Mark> = nodes
        .step_by(every)
        .map(|([x, y, w, h], color)| {
            let side = [w, h].map(|v| (v * scale).max(least));
            let at = [(x - left) * scale, (y - top) * scale];
            Mark::Filled([at[0], at[1], side[0], side[1]], 0.0, color)
        })
        .collect();
    let [x0, y0, x1, y1] = look.visible;
    let line = layout.shape.line_strong;
    let within = |v: f32, i: usize| v.clamp(line / 2.0, size[i] - line / 2.0);
    let low = [
        within((x0 - left) * scale, 0),
        within((y0 - top) * scale, 1),
    ];
    let high = [
        within((x1 - left) * scale, 0),
        within((y1 - top) * scale, 1),
    ];
    let part = [
        low[0],
        low[1],
        (high[0] - low[0]).max(line),
        (high[1] - low[1]).max(line),
    ];
    drawn.push(Mark::Frame(part, line, tokens.highlight));
    let margin = layout.space.related;
    let words = kit.ext::<GraphMessages>();
    el().key(format!("{key}/overview"))
        .role("img")
        .label(words.overview.clone())
        .absolute(
            viewport[0] - size[0] - 2.0 * margin,
            viewport[1] - size[1] - 2.0 * margin,
        )
        .size(size[0] + margin, size[1] + margin)
        .radius(layout.shape.control)
        .fill(kit.c.bg_base)
        .border(layout.shape.line, kit.c.border_muted)
        .cursor(Cursor::Pointer)
        .on_drag(move |s: &mut S, drag, tx| {
            let at = [drag.x, drag.y].map(|v| (v - margin / 2.0) / scale);
            if drag.phase != Phase::Up {
                center(s, [at[0] + left, at[1] + top], tx);
            }
        })
        .child(
            el().absolute(margin / 2.0, margin / 2.0)
                .size(size[0], size[1])
                .child(marks(format!("{key}/overview/drawing"), drawn)),
        )
}
