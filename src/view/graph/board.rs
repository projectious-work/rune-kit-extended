//! The pane that large networks, tree diagrams and topologies share: it zooms and pans, says what a
//! tap hit and shows an overview map. It draws anew at each step, so that only what is near is built.

use std::cell::Cell;
use std::rc::Rc;

use rune::{Color, Cursor, Drag, El, Icon, Phase, Tx, el};
use rune_kit::Kit;
use rune_kit::zoom_pan::{CanvasBounds, DRAG_THRESHOLD, ZoomPan, ZoomPanGeom, ZoomPanView};

use super::pane::{self, MAX_SCALE, MIN_SCALE, Move};
use crate::model::base::Id;
use crate::view::messages::GraphMessages;
use crate::view::patterns::{Act, Fold, FoldedLine, ToolItem};
use crate::view::render::{Mark, Roll, marks, rolled};
use crate::view::tokens::{GraphTokens, measures};

/// A pane with a small map in its corner.
static MAP: Icon = Icon {
    name: "graph-overview-map",
    view: 16.0,
    body: r#"<g stroke="currentColor" fill="none" stroke-width="1.3" stroke-linejoin="round"><rect x="1.8" y="2.8" width="12.4" height="10.4" rx="1.6"/><rect x="8" y="7.6" width="4" height="3.4" rx="0.5" fill="currentColor"/></g>"#,
};

/// The most nodes that the overview map draws.
const OVERVIEW: usize = 2_000;

/// How a drawing is looked at.
#[derive(Debug, Default)]
pub(super) struct Board {
    zoom: ZoomPan,
    /// The view when a drag began, how far the pointer had moved, and whether it pans.
    drag: Option<(ZoomPanView, [f32; 2], bool)>,
    /// Whether the overview map shows; without a word of the user, where it helps.
    overview: Option<bool>,
    /// Whether the user has zoomed or moved, or asked for all of it.
    touched: bool,
    /// Whether the look starts again with the next build.
    fresh: Cell<bool>,
    /// How far the look is moved: the first one until the user moves it, and later ones where the pane
    /// has another size.
    shift: Cell<[f32; 2]>,
    /// The point of the content at its top left corner.
    origin: Cell<[f32; 2]>,
    /// How far a change of the content moved the look beyond where Rune lets it pan.
    slip: [f32; 2],
    /// The size of the pane for which the user chose the look; none where all of it shows.
    anchor: Option<[f32; 2]>,
    /// Whether the content stays where it is although it would fit into the middle of the pane: after a
    /// part was moved, the others must not jump. It ends when all of it is asked for.
    loose: bool,
    /// The line of buttons above the pane.
    pub(super) tools: Fold,
}

/// The first look at a drawing that would be too small to read if all of it was in the pane.
#[derive(Clone, Copy, Debug)]
pub(super) struct Start {
    /// The least scale of the first look.
    pub(super) least: f32,
    /// The point of the content that it brings towards the middle.
    pub(super) toward: [f32; 2],
    /// Whether a drawing that is smaller than the pane is enlarged until it fits.
    pub(super) grows: bool,
}

/// A press on the pane that did not move it, in points of the content.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Tap {
    pub(super) at: [f32; 2],
    /// Whether it is the second one of a double click.
    pub(super) twice: bool,
}

/// How handlers reach the board in the state of the host.
pub(super) type Reach<S> = Rc<dyn Fn(&mut S) -> &mut Board>;

/// What takes a drag on the pane before the board does; `true` where the board does not get it.
pub(super) type Grab<S> = Rc<dyn Fn(&mut S, &Drag, &mut Tx) -> bool>;

impl Board {
    /// Forgets how the drawing was looked at: it starts again.
    pub(super) fn forget(&mut self) {
        self.zoom = ZoomPan::new();
        self.touched = false;
        self.fresh.set(true);
        self.shift.set([0.0; 2]);
        self.slip = [0.0; 2];
        self.anchor = None;
        self.loose = false;
    }

    /// Whether the user has zoomed or moved.
    pub(super) fn touched(&self) -> bool {
        self.touched
    }

    /// Whether the look starts again, so that there is nothing to keep in its place.
    pub(super) fn fresh(&self) -> bool {
        self.fresh.get()
    }

    pub(super) fn scale(&self) -> f32 {
        self.zoom.scale()
    }

    /// Makes the first look one that the user can change: the same place and scale.
    fn take(&mut self, tx: &mut Tx) {
        if self.touched {
            if self.shift.get() != [0.0; 2] {
                self.hold(tx);
            }
            return;
        }
        self.touched = true;
        self.hold(tx);
        let geom = self.zoom.geom();
        self.zoom.measure(ZoomPanGeom {
            min_scale: MIN_SCALE,
            ..geom
        });
    }

    pub(super) fn step(&mut self, step: Move, tx: &mut Tx) {
        self.take(tx);
        if step == Move::Fit && self.loose {
            self.loose = false;
            let geom = self.zoom.geom();
            self.measure(geom.content, geom.viewport, geom.padding, None);
        }
        match step {
            // The content moves against the look.
            Move::Pan(by) => self.pan(by.map(|v| -v), tx),
            _ => pane::apply(&mut self.zoom, step, tx),
        }
        if step == Move::Fit {
            self.slip = [0.0; 2];
        }
        self.anchor = (step != Move::Fit).then(|| self.zoom.geom().viewport);
    }

    /// Says where the content begins, for one that does not begin at 0, 0.
    pub(super) fn begin_at(&self, origin: [f32; 2]) {
        self.origin.set(origin);
    }

    /// Takes the sizes of this build.
    pub(super) fn measure(
        &self,
        content: [f32; 2],
        viewport: [f32; 2],
        padding: f32,
        start: Option<Start>,
    ) {
        self.fresh.set(false);
        let grows = start.map_or(self.zoom.geom().grows, |s| s.grows);
        let start = start.filter(|_| !self.touched);
        let content = content.map(|v| v.max(1.0));
        let (scale, _) = self.zoom.measure(ZoomPanGeom {
            content,
            viewport,
            padding,
            min_scale: start.map_or(MIN_SCALE, |s| s.least),
            max_scale: MAX_SCALE,
            grows,
            bounds: if self.loose {
                CanvasBounds::Unbounded
            } else {
                CanvasBounds::Bounded
            },
        });
        // Rune holds the middle of the pane. When a list below it grows, the drawing must not move.
        let moved = self.anchor.map_or([0.0; 2], |before| {
            [0, 1].map(|i| (before[i] - viewport[i]) / 2.0)
        });
        self.shift.set(moved);
        if let Some(start) = start {
            self.shift.set([0.0; 2]);
            let here = self.place(start.toward);
            self.shift.set([0, 1].map(|i| {
                let most = (content[i] * scale + 2.0 * padding - viewport[i]).max(0.0) / 2.0;
                (viewport[i] / 2.0 - here[i]).clamp(-most, most)
            }));
        }
    }

    /// Where a point of the content is in the pane.
    pub(super) fn place(&self, at: [f32; 2]) -> [f32; 2] {
        let ([x, y], [left, top]) = (self.shift.get(), self.origin.get());
        let at = self.zoom.to_viewport([at[0] - left, at[1] - top]);
        [at[0] + x + self.slip[0], at[1] + y + self.slip[1]]
    }

    /// Which point of the content is there in the pane.
    pub(super) fn content(&self, at: [f32; 2]) -> [f32; 2] {
        let ([x, y], [left, top]) = (self.shift.get(), self.origin.get());
        let at = self
            .zoom
            .to_content([at[0] - x - self.slip[0], at[1] - y - self.slip[1]]);
        [at[0] + left, at[1] + top]
    }

    /// The size of the pane.
    pub(super) fn viewport(&self) -> [f32; 2] {
        self.zoom.geom().viewport
    }

    /// The point of the content in the middle of the pane.
    pub(super) fn middle(&self) -> [f32; 2] {
        self.content(self.zoom.geom().viewport.map(|v| v / 2.0))
    }

    /// The part of the content that the pane shows, as `[left, top, right, bottom]`.
    pub(super) fn visible(&self) -> [f32; 4] {
        let [x0, y0] = self.content([0.0, 0.0]);
        let [x1, y1] = self.content(self.zoom.geom().viewport);
        [x0, y0, x1, y1]
    }

    /// Pans so that a box of the content shows, if it does not.
    pub(super) fn reveal(&mut self, [x, y, w, h]: [f32; 4], tx: &mut Tx) {
        let viewport = self.zoom.geom().viewport;
        if viewport[0] <= 0.0 {
            return;
        }
        let low = self.place([x, y]);
        let high = self.place([x + w, y + h]);
        let delta = [0, 1].map(|i| {
            if high[i] - low[i] > viewport[i] {
                (viewport[i] - high[i] - low[i]) / 2.0
            } else if low[i] < 0.0 || high[i] > viewport[i] {
                // Into the middle, so that what is around it shows too.
                (viewport[i] - high[i] - low[i]) / 2.0
            } else {
                0.0
            }
        });
        if delta != [0.0; 2] {
            self.take(tx);
            self.pan(delta, tx);
        }
    }

    /// Brings a point of the content to the middle of the pane.
    fn center(&mut self, at: [f32; 2], tx: &mut Tx) {
        self.take(tx);
        let viewport = self.zoom.geom().viewport;
        let here = self.place(at);
        let delta = [0, 1].map(|i| viewport[i] / 2.0 - here[i]);
        self.pan(delta, tx);
    }

    /// Keeps the scale and what is in the pane, also where the content changes its size.
    pub(super) fn still(&mut self, tx: &mut Tx) {
        if !self.touched {
            self.take(tx);
        } else if self.anchor.is_none() {
            self.hold(tx);
        }
    }

    fn hold(&mut self, tx: &mut Tx) {
        let (scale, [x, y]) = self.zoom.resolved();
        let shift = self.shift.replace([0.0; 2]);
        let pan = [x + shift[0], y + shift[1]];
        self.zoom.set_view(ZoomPanView::Held { scale, pan }, tx);
        self.anchor = Some(self.zoom.geom().viewport);
    }

    /// Takes the new size of the content, and pans so that its point `at` is there in the pane.
    pub(super) fn pin(&mut self, content: [f32; 2], at: [f32; 2], there: [f32; 2], tx: &mut Tx) {
        let geom = self.zoom.geom();
        self.measure(content, geom.viewport, geom.padding, None);
        let here = self.place(at);
        self.zoom
            .pan_by([there[0] - here[0], there[1] - here[1]], tx);
        // Rune keeps content that fits in the middle; the rest of the way is ours.
        let here = self.place(at);
        self.slip = [0, 1].map(|i| self.slip[i] + there[i] - here[i]);
    }

    /// Pans by points of the pane.
    pub(super) fn nudge(&mut self, by: [f32; 2], tx: &mut Tx) {
        self.take(tx);
        self.pan(by, tx);
    }

    /// Pans while something is dragged near an edge, so that it can go to a place out of view.
    #[cfg(any(feature = "drawings", feature = "node-editor"))]
    pub(super) fn follow_edge(&mut self, drag: &Drag, kit: &Kit, tx: &mut Tx) {
        let layout = measures(kit);
        let (edge, step) = (layout.space.section, layout.space.control);
        let by = [(drag.x, drag.w), (drag.y, drag.h)].map(|(at, far)| {
            if far < 4.0 * edge {
                0.0
            } else if at < edge {
                step
            } else if at > far - edge {
                -step
            } else {
                0.0
            }
        });
        if by != [0.0; 2] {
            self.nudge(by, tx);
        }
    }

    /// Pans. What Rune does not go takes back what a change moved, so that every side can be reached.
    fn pan(&mut self, by: [f32; 2], tx: &mut Tx) {
        let before = self.place([0.0; 2]);
        self.zoom.pan_by(by, tx);
        let after = self.place([0.0; 2]);
        for i in 0..2 {
            let rest = by[i] - (after[i] - before[i]);
            if rest * self.slip[i] < 0.0 {
                self.slip[i] += rest.clamp(-self.slip[i].abs(), self.slip[i].abs());
            }
        }
    }

    /// Lets the content stay out of the middle of the pane from now on.
    #[cfg(feature = "drawings")]
    pub(super) fn loosen(&mut self) {
        self.loose = true;
    }

    fn roll(&mut self, roll: Roll, tx: &mut Tx) {
        self.take(tx);
        match roll {
            Roll::Pan(by) => {
                self.pan(by, tx);
            }
            Roll::Zoom(factor, at) => {
                let at = [at[0] - self.slip[0], at[1] - self.slip[1]];
                self.zoom.zoom_at(self.zoom.scale() * factor, at, tx);
            }
        }
    }

    /// Follows a drag on the pane, and says where it was only a press.
    pub(super) fn drag(&mut self, drag: &Drag, tx: &mut Tx) -> Option<Tap> {
        match drag.phase {
            Phase::Down => self.drag = Some((self.zoom.view(), [0.0; 2], false)),
            Phase::Move => {
                let (from, last, panning) = self.drag?;
                let travel = [drag.dx, drag.dy];
                if panning || travel[0].hypot(travel[1]) >= DRAG_THRESHOLD {
                    self.take(tx);
                    let by = [travel[0] - last[0], travel[1] - last[1]];
                    self.pan(by, tx);
                    self.drag = Some((from, travel, true));
                }
            }
            Phase::Up => {
                let (from, _, panning) = self.drag.take()?;
                if drag.cancelled() {
                    if panning {
                        self.zoom.set_view(from, tx);
                    }
                } else if !panning {
                    return Some(Tap {
                        at: self.content([drag.x, drag.y]),
                        twice: drag.clicks == 2,
                    });
                }
            }
        }
        None
    }

    /// Whether the overview map shows in this build.
    pub(super) fn overview_shows(&self, kit: &Kit) -> bool {
        let room = self.zoom.geom().viewport[0] >= measures(kit).size.touch * 12.0;
        // Whether something lies outside; rounding must not count.
        let [_, _, w, h] = self.zoom.content_rect();
        let [across, down] = self.zoom.geom().viewport;
        self.overview.unwrap_or(room && (w > across || h > down))
    }

    /// Shows the overview map, hides it, or leaves it to the room and the scale.
    pub(super) fn set_overview(&mut self, shows: Option<bool>) {
        self.overview = shows;
    }
}

/// The pane `key`, which zooms and pans and gives itself the keys when it is pressed.
pub(super) fn pane<S: 'static>(
    key: &str,
    label: String,
    board: &Board,
    reach: &Reach<S>,
    grab: Option<Grab<S>>,
    tapped: impl Fn(&mut S, Tap, &mut Tx) + 'static,
) -> El {
    let (drags, rolls, own) = (Rc::clone(reach), Rc::clone(reach), key.to_owned());
    let pans = board.drag.is_some_and(|(_, _, panning)| panning);
    let pane = el()
        .key(key.to_owned())
        .role("group")
        .label(label)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .clip_soft(0.0)
        .focusable(true)
        .cursor(if pans {
            Cursor::Grabbing
        } else {
            Cursor::Default
        })
        .on_drag(move |s: &mut S, drag, tx| {
            if drag.phase == Phase::Down {
                tx.focus(own.clone(), false);
            }
            if grab.as_ref().is_some_and(|grab| grab(s, drag, tx)) {
                return;
            }
            if let Some(tap) = drags(s).drag(drag, tx) {
                tapped(s, tap, tx);
            }
        });
    rolled(pane, move |s: &mut S, roll, tx| rolls(s).roll(roll, tx))
}

/// The buttons that zoom and the switch of the overview map.
pub(super) fn bar<S: 'static>(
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
pub(super) fn overview_tool(shows: bool, kit: &Kit) -> ToolItem {
    let words = kit.ext::<GraphMessages>();
    ToolItem::switch(Id::new("overview-toggle"), words.overview.clone(), shows).icon_only(&MAP)
}

/// The content at its natural size, drawn at the scale and place of the board.
pub(super) fn scaled(board: &Board, size: [f32; 2], children: Vec<El>) -> El {
    let [x, y] = board.place([0.0; 2]);
    el().absolute(x, y)
        .size(size[0].max(1.0), size[1].max(1.0))
        .origin(0.0, 0.0)
        .scale(board.scale())
        .children(children)
}

/// Whether two boxes `[left, top, right, bottom]` touch.
pub(super) fn touch(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3]
}

/// The overview map of a board: the nodes as small boxes, and what the pane shows of them. A press or
/// drag moves the pane there.
pub(super) fn overview<S: 'static>(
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
pub(super) struct Overview {
    /// The size of the pane.
    pub(super) viewport: [f32; 2],
    /// What the pane shows, as `[left, top, right, bottom]` of the content.
    pub(super) visible: [f32; 4],
    /// All of the content, as `[left, top, width, height]`.
    pub(super) content: [f32; 4],
}

/// The overview map; `center` brings a point of the content to the middle of the pane.
pub(super) fn overview_map<S: 'static>(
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
