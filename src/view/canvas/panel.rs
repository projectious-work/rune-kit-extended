//! The panels beside a canvas: what to put on it, its contents, its slides, and the look of what is
//! chosen; and the map in its corner.

use std::rc::Rc;

use rune::{El, LiveRegion, Tx, col, el, row, text};
use rune_kit::{IconButton, IconButtonVariant, Kit, glyphs};

use super::camera::Camera;
use super::create_panel::{CreateItem, CreatePanel, CreateState};
use super::look_panel::{LOOK_PANEL_WIDTH, LookPanel, LookPanelState};
use super::object::ObjectState;
use super::overview::{ContentsList, OverviewMap, OverviewState};
use super::paint::Colors;
use super::poker::{self, PokerPanel};
use super::slides::{DrawPart, Presentation, SlideList, SlidesEvent, SlidesState};
use super::state::CanvasState;
use super::tool::CanvasTool;
use super::view::{Link, SlotView, painter};
use super::writing::{Fonts, make_room};
use crate::model::canvas::{
    Element, Form, Head, Layout, LookChange, Object, Shared, Stop, TemplateWords, Words, restyle,
    settle,
};
use crate::view::messages::{
    CanvasCreateMessages, CanvasLookMessages, CanvasPokerMessages, CanvasRecordsMessages,
    CanvasSlidesMessages,
};
use crate::view::tokens::{Design, measures, text_roles};

/// The width of a panel at the side, in points.
const WIDTH: f32 = 300.0;
/// The share of the height that a panel below the drawing has, in a narrow view.
const SHARE: f32 = 0.45;

/// A panel beside the drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CanvasPanel {
    /// Shapes, objects and templates to put on the canvas.
    Create,
    /// All that stands on the canvas, in the order in which one reads it.
    Contents,
    /// The frames as slides, and the start of the presentation.
    Slides,
    /// The look of what is chosen, or of what is drawn next.
    Look,
    /// Planning poker for what is chosen.
    Poker,
}

/// Which panels are open, and what the user does in them.
#[derive(Debug)]
pub(super) struct Panels {
    /// The panel at the left.
    side: Option<CanvasPanel>,
    look_open: bool,
    pub(super) map: bool,
    create: CreateState,
    look: LookPanelState,
    pub(super) slides: SlidesState,
    pub(super) overview: OverviewState,
    pub(super) poker: PokerPanel,
}

impl Default for Panels {
    fn default() -> Panels {
        Panels {
            side: None,
            look_open: false,
            map: false,
            create: CreateState::default(),
            look: LookPanelState::default(),
            slides: SlidesState::default(),
            overview: OverviewState::default(),
            poker: PokerPanel::new(),
        }
    }
}

impl Panels {
    pub(super) fn is_open(&self, panel: CanvasPanel) -> bool {
        match panel {
            CanvasPanel::Look => self.look_open,
            other => self.side == Some(other),
        }
    }

    /// Other elements are chosen now.
    pub(super) fn chosen(&mut self) {
        self.look.fold();
    }
}

impl CanvasState {
    /// Whether this panel is open.
    pub fn panel_is_open(&self, panel: CanvasPanel) -> bool {
        self.panels.is_open(panel)
    }

    /// Opens a panel or closes it. The panel with the look stands at one side, one of the others at the
    /// other; where there is no room for two, the one before closes.
    pub fn set_panel(&mut self, panel: CanvasPanel, open: bool) {
        let alone = self.room.get()[0] < TWO;
        let name = Rc::clone(&self.name.borrow());
        let panels = &mut self.panels;
        panels.create.set_key(format!("{name}/create"));
        panels.look.set_key(format!("{name}/look"));
        match (panel, open) {
            (CanvasPanel::Look, true) => {
                panels.look_open = true;
                if alone {
                    panels.side = None;
                }
            }
            (CanvasPanel::Look, false) => panels.look_open = false,
            (other, true) => {
                panels.side = Some(other);
                panels.look_open &= !alone;
            }
            (other, false) => {
                if panels.side == Some(other) {
                    panels.side = None;
                }
            }
        }
    }

    /// Changes the look of what is chosen, and that of what is drawn next.
    pub(super) fn relook(&mut self, change: LookChange, fonts: &Fonts) -> bool {
        self.take_back();
        let mut sample = self.sample();
        change.apply(&mut sample);
        self.learn(sample);
        let before = self.canvas.clone();
        self.redraw(change, fonts);
        self.commit(before)
    }

    /// Shows what a change would be, or takes that back.
    pub(super) fn try_look(&mut self, change: Option<LookChange>, fonts: &Fonts) {
        self.take_back();
        if let Some(change) = change {
            self.tried = Some(self.canvas.clone());
            self.redraw(change, fonts);
        }
    }

    fn take_back(&mut self) {
        if let Some(before) = self.tried.take() {
            self.canvas = before;
        }
    }

    fn redraw(&mut self, change: LookChange, fonts: &Fonts) {
        let changed = restyle(&mut self.canvas, &self.chosen, change);
        if change.moves_letters() {
            make_room(&mut self.canvas, &changed, fonts);
        }
        if change.moves_letters() || change.moves_lines() {
            settle(&mut self.canvas, &changed);
        }
    }

    /// An element as the tool that is taken would draw it.
    fn sample(&self) -> Element {
        let id = crate::model::base::Id::new("sample");
        let mut element = match self.tool {
            CanvasTool::Arrow | CanvasTool::Line => {
                let mut element = Element::line(id, &[[0.0; 2], [1.0; 2]], self.heads);
                if let Form::Line(line) = &mut element.form {
                    line.course = self.course;
                    if self.tool == CanvasTool::Line {
                        line.heads = [Head::None; 2];
                    }
                }
                element
            }
            CanvasTool::Text => Element::new(id, Form::Text(self.words.clone()), [0.0; 4]),
            _ => Element::new(id, Form::Rectangle, [0.0, 0.0, 1.0, 1.0]),
        };
        element.look = self.look;
        if !matches!(element.form, Form::Text(_)) {
            element.label = Some(Words {
                text: "a".into(),
                ..self.words.clone()
            });
        }
        element
    }

    fn learn(&mut self, sample: Element) {
        self.look = sample.look;
        match sample.form {
            Form::Text(words) => self.words = words,
            Form::Line(line) => {
                self.course = line.course;
                if self.tool == CanvasTool::Arrow {
                    self.heads = line.heads;
                }
            }
            _ => {}
        }
        if let Some(label) = sample.label {
            let text = std::mem::take(&mut self.words.text);
            self.words = Words { text, ..label };
        }
    }

    /// Goes to a stop on the way through the drawing.
    pub(super) fn go(&mut self, stop: &Stop) {
        self.choose(stop.ids.iter().cloned());
        if let Some(first) = stop.ids.first() {
            self.reveal(first);
        }
    }
}

/// The least width in which two panels stand beside the drawing, in points.
const TWO: f32 = 920.0;

/// What draws a part of the drawing for the slides.
fn draw_part<S: 'static>(
    link: &Link<S>,
    slot: Option<&SlotView<S>>,
    alone: bool,
    kit: &Kit,
) -> DrawPart<S> {
    let (link, slot, kit) = (link.clone(), slot.cloned(), kit.clone());
    Rc::new(move |s: &S, area: [f32; 4], size: [f32; 2]| {
        let state = (link.get)(s);
        let colors = Colors::new(&kit, state.canvas.ground);
        let ground = colors.ground;
        let scale = size[0] / area[2].max(1.0);
        let camera = Camera {
            at: [area[0], area[1]],
            scale,
        };
        let place = area.map(|v| v.round().to_string()).join("/");
        let kind = if alone { "slide" } else { "small" };
        let key = format!("{}/{kind}/{place}", link.key);
        let mut painter = painter(&link, s, &kit, colors, camera, slot.as_ref());
        painter.key = &key;
        painter.still = true;
        // A view of the host has keys of its own and can be there only once.
        painter.slot = painter.slot.filter(|_| alone);
        painter.idle = ObjectState::default();
        el().size(size[0], size[1])
            .clip_soft(0.0)
            .fill(ground)
            .children(painter.elements(size))
            .inert()
    })
}

/// The presentation over all, while one runs.
pub(super) fn presentation<S: 'static>(
    link: &Link<S>,
    s: &S,
    slot: Option<&SlotView<S>>,
    kit: &Kit,
    layer: &mut Vec<El>,
) {
    let state = (link.get)(s);
    if state.panels.slides.presents().is_none() {
        return;
    }
    let (reach, ends) = (link.get_mut, link.clone());
    let deck = &state.canvas.deck;
    Presentation::new(
        format!("{}/show", link.key),
        deck,
        deck.slides(&state.canvas),
        state.panels.overview.way(&state.canvas, deck),
        move |s: &mut S| &mut reach(s).panels.slides,
        draw_part(link, slot, true, kit),
    )
    .ground(Colors::new(kit, state.canvas.ground).ground)
    .on_event(move |s: &mut S, event, tx| {
        if let SlidesEvent::Ended(frame) = event {
            (ends.get_mut)(s).reveal(&frame);
            tx.focus(ends.stage(), true);
        }
    })
    .build(s, &state.panels.slides, kit, layer);
}

/// The small map, for the corner of the drawing.
fn map<S: 'static>(link: &Link<S>, state: &CanvasState, kit: &Kit) -> El {
    let (reach, center) = (link.get_mut, link.get_mut);
    let visible = state.look_at().shown(state.view.get());
    let space = measures(kit).space.related;
    let map = OverviewMap::new(
        format!("{}/map", link.key),
        &state.canvas,
        visible,
        move |s: &mut S| &mut reach(s).panels.overview,
        move |s: &mut S, at, _| {
            let state = center(s);
            let view = state.view.get();
            let camera = state.camera_mut();
            camera.at = [0, 1].map(|i| at[i] - view[i] / camera.scale / 2.0);
        },
    );
    el().pin(None, None, Some(space), Some(space))
        .child(map.build(&state.panels.overview, kit))
}

/// The drawing between its panels, or above one in a narrow view.
pub(super) fn beside<S: 'static>(
    drawing: El,
    link: &Link<S>,
    s: &S,
    slot: Option<&SlotView<S>>,
    kit: &Kit,
) -> El {
    let state = (link.get)(s);
    let space = measures(kit).space;
    let map = state.panels.map.then(|| map(link, state, kit));
    // With a key it stays the same element, and keeps the focus, when a panel opens beside it.
    let drawing = col()
        .key(format!("{}/drawing", link.key))
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .self_stretch()
        .child(drawing)
        .children(map)
        .children(poker::invitation(link, state, kit));
    let [wide, high] = state.room.get();
    let narrow = wide < kit.ext::<Design>().breakpoint.small;
    let side = state.panels.side;
    let looks = state.panels.look_open && !state.reads;
    let size = |width: f32| {
        if narrow {
            [wide, (high * SHARE).round()]
        } else {
            [width, 0.0]
        }
    };
    let side = side.map(|panel| framed(panel, size(WIDTH), link, s, slot, kit));
    let look = looks.then(|| {
        let width = LOOK_PANEL_WIDTH + 2.0 * space.page;
        framed(CanvasPanel::Look, size(width), link, s, slot, kit)
    });
    let all = if narrow {
        // One is open at a time here, and the drawing stays to be seen above it.
        col().child(drawing).children(look.or(side))
    } else {
        row().children(side).child(drawing).children(look)
    };
    all.grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .self_stretch()
        .gap(space.related)
}

/// A panel with its name and the button that closes it. A height of 0 is that of the drawing.
fn framed<S: 'static>(
    panel: CanvasPanel,
    [width, height]: [f32; 2],
    link: &Link<S>,
    s: &S,
    slot: Option<&SlotView<S>>,
    kit: &Kit,
) -> El {
    let layout = measures(kit);
    let state = (link.get)(s);
    let slides = kit.ext::<CanvasSlidesMessages>();
    let name = match panel {
        CanvasPanel::Create => kit.ext::<CanvasCreateMessages>().title.clone(),
        CanvasPanel::Contents => slides.contents.clone(),
        CanvasPanel::Slides => slides.slides.clone(),
        CanvasPanel::Look => kit.ext::<CanvasLookMessages>().look.clone(),
        CanvasPanel::Poker => kit.ext::<CanvasPokerMessages>().title.clone(),
    };
    let padding = layout.space.page;
    let body = match panel {
        CanvasPanel::Create => create(link, s, width - 2.0 * padding, kit),
        CanvasPanel::Contents => contents(link, state, kit),
        CanvasPanel::Slides => slide_list(link, s, slot, kit),
        CanvasPanel::Look => look(link, state, kit),
        CanvasPanel::Poker => poker::panel(link, s, width - 2.0 * padding, kit),
    };
    // The panel with the look scrolls with its edges.
    let body = if panel == CanvasPanel::Look {
        body
    } else {
        body.min_w(0.0)
    };
    let part = match panel {
        CanvasPanel::Create => "create",
        CanvasPanel::Contents => "contents",
        CanvasPanel::Slides => "slides",
        CanvasPanel::Look => "look",
        CanvasPanel::Poker => "poker",
    };
    let closes = link.clone();
    let least = layout.target;
    let close = IconButton::new(&glyphs::CLOSE)
        .variant(IconButtonVariant::GhostMuted)
        .help(link.messages.close.clone())
        .on_press(move |s: &mut S, tx: &mut Tx| {
            (closes.get_mut)(s).set_panel(panel, false);
            tx.focus(closes.stage(), true);
        })
        .build(kit)
        .min_w(least)
        .min_h(least)
        .key(format!("{}/{part}-panel/close", link.key))
        .label(link.messages.close.clone());
    let roles = text_roles(kit);
    let head = row()
        .w_full()
        .items_center()
        .justify_between()
        .px(padding)
        .child(
            text(name.clone())
                .role("heading")
                .font(roles.style(roles.h5))
                .color(kit.c.text_base),
        )
        .child(close);
    let inner = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(if panel == CanvasPanel::Look {
            0.0
        } else {
            padding
        })
        .child(body);
    let all = col()
        .key(format!("{}/{part}-panel", link.key))
        .role("region")
        .label(name)
        .w(width)
        .self_stretch()
        .min_h(0.0)
        .py(layout.space.related)
        .gap(layout.space.related)
        .radius(layout.shape.panel)
        .border(layout.shape.line, kit.c.border_base)
        .fill(kit.c.bg_base)
        .clip_soft(0.0)
        .child(head)
        .child(inner);
    if height > 0.0 { all.h(height) } else { all }
}

fn create<S: 'static>(link: &Link<S>, s: &S, width: f32, kit: &Kit) -> El {
    let (get, get_mut) = (link.get, link.get_mut);
    let picks = link.clone();
    let words = kit.ext::<TemplateWords>().into_owned();
    let names = kit.ext::<CanvasCreateMessages>().into_owned();
    let tasks = kit.ext::<CanvasRecordsMessages>().into_owned();
    CreatePanel::new(
        move |s: &S| &get(s).panels.create,
        move |s: &mut S| &mut get_mut(s).panels.create,
        move |s: &mut S, item, tx| {
            let list = match item {
                CreateItem::Board => Some((Layout::Columns, item.name(&names))),
                CreateItem::Timeline => Some((Layout::Timeline, item.name(&names))),
                _ => None,
            };
            let done = picks.act(s, tx, |state| match list {
                // Not empty, so that one sees at once what it is for.
                Some((layout, title)) => {
                    let list = Object::Records(tasks.starter(title, layout));
                    !state.reads && state.put_object(list, None).is_ok()
                }
                None => state.create(item, &words, None).is_ok(),
            });
            if !done {
                tx.announce(picks.messages.full.clone(), LiveRegion::Assertive);
                return;
            }
            tx.focus(picks.stage(), true);
        },
    )
    .untitled()
    .width(width)
    .build(s, kit)
}

fn contents<S: 'static>(link: &Link<S>, state: &CanvasState, kit: &Kit) -> El {
    let goes = link.clone();
    ContentsList::new(
        format!("{}/contents", link.key),
        state.panels.overview.way(&state.canvas, &state.canvas.deck),
        state.chosen.last(),
        move |s: &mut S, stop, tx| goes.act(s, tx, |state| state.go(stop)),
    )
    .build(kit)
}

fn slide_list<S: 'static>(link: &Link<S>, s: &S, slot: Option<&SlotView<S>>, kit: &Kit) -> El {
    let state = (link.get)(s);
    let deck = &state.canvas.deck;
    let (reach, does) = (link.get_mut, link.clone());
    SlideList::new(
        format!("{}/slides", link.key),
        deck,
        deck.slides(&state.canvas),
        move |s: &mut S| &mut reach(s).panels.slides,
        draw_part(link, slot, false, kit),
    )
    .untitled()
    .on_event(move |s: &mut S, event, tx| {
        does.act(s, tx, |state| match event {
            SlidesEvent::Chosen(slide) => {
                state.choose([slide.id]);
                state.show(slide.area);
            }
            SlidesEvent::Changed(change) => {
                state.stop();
                let before = state.canvas.clone();
                let mut deck = before.deck.clone();
                // Refused only where the notes are too long.
                if deck.apply(&before, change) == Ok(true) {
                    state.canvas.deck = deck;
                    state.commit(before);
                }
            }
            _ => {}
        });
    })
    .build(&state.panels.slides, kit)
}

fn look<S: 'static>(link: &Link<S>, state: &CanvasState, kit: &Kit) -> El {
    let get_mut = link.get_mut;
    let [changes, tries, acts] = std::array::from_fn(|_| link.clone());
    let picked = state.picked();
    let sample = state.sample();
    let shared = if picked.is_empty() {
        Shared::of(&[&sample])
    } else {
        Shared::of(&picked)
    };
    let panel = LookPanel::new(&state.panels.look, shared, move |s: &mut S| {
        &mut get_mut(s).panels.look
    })
    .on_change(move |s: &mut S, change, tx| {
        changes.act(s, tx, |state| state.relook(change, &changes.fonts));
    })
    .on_preview(move |s: &mut S, change, _| {
        (tries.get_mut)(s).try_look(change, &tries.fonts);
    });
    if picked.is_empty() {
        panel.build(kit)
    } else {
        panel
            .on_act(move |s: &mut S, act, tx| {
                acts.run(s, act.into(), tx);
            })
            .build(kit)
    }
}
