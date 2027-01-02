//! The layer around a view.

use std::rc::Rc;

use rune::{El, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Kit};

use super::map::{MarkMap, MarkPart, MarkShown};
use super::place::{Look, Parts, Spotted, Told};
use super::scene::{Places, Scene, Spread, unscoped};
use super::state::{MarkStanding, MarksState};
use super::{bar, draw, measure, talk, tools};
use crate::model::base::effort::brief;
use crate::model::base::{Id, RequestId};
use crate::model::marks::{Mark, MarkAnchor, MarkChange, MarkWords};
use crate::view::comments::Comments;
use crate::view::messages::{MarkMessages, fill};
use crate::view::render::clipped;
use crate::view::tokens::{Design, Readable, caption, measures};

/// How many frames the layer waits for something that came after the scene was read.
const LOOKS: u8 = 4;

/// What the user did. The host answers a request with [`MarksState::done`] or
/// [`MarksState::failed`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum MarkEvent {
    /// Wants to change something. The mark shows the change when the host says that it is done.
    Change {
        /// What the answer names.
        request: RequestId,
        /// What shall change. The host stores it and checks whether the user may.
        change: MarkChange,
    },
    /// Chose a mark.
    Opened(Id),
}

type Handler<S> = Rc<dyn Fn(&mut S, MarkEvent, &mut Tx)>;

/// The functions through which the handlers reach the host.
pub(super) struct Link<S> {
    pub(super) key: Rc<str>,
    get: Rc<dyn Fn(&S) -> &MarksState>,
    get_mut: Rc<dyn Fn(&mut S) -> &mut MarksState>,
    emit: Option<Handler<S>>,
    map: Option<Rc<dyn MarkMap<S>>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            key: Rc::clone(&self.key),
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            emit: self.emit.clone(),
            map: self.map.clone(),
        }
    }
}

#[cfg(feature = "stories")]
impl Link<MarksState> {
    /// For a story, whose state are the marks alone.
    pub(super) fn of_state() -> Link<MarksState> {
        Link {
            key: "story-marks".into(),
            get: Rc::new(|state| state),
            get_mut: Rc::new(|state| state),
            emit: Some(Rc::new(|_, _, _| {})),
            map: None,
        }
    }
}

/// The view and the state of the host, for questions about what does not show.
struct Knows<'a, S> {
    link: &'a Link<S>,
    s: &'a S,
}

impl<S: 'static> Told for Knows<'_, S> {
    fn part(&self, anchor: &MarkAnchor) -> Option<MarkPart> {
        self.link.map.as_ref()?.part(self.s, anchor)
    }

    fn has(&self, anchor: &MarkAnchor) -> Option<bool> {
        self.link.map.as_ref()?.has(self.s, anchor)
    }

    fn has_words(&self, anchor: &MarkAnchor, words: &MarkWords) -> Option<bool> {
        self.link.map.as_ref()?.has_words(self.s, anchor, words)
    }
}

/// Where an element is in the window, as the view is built.
fn in_window(name: &str) -> Option<[f32; 4]> {
    match unscoped(name) {
        (Some(scope), key) => rune::memo::window_layout_in(scope, key),
        (None, key) => rune::memo::window_layout(key),
    }
}

/// What is there as an event is handled.
pub(super) struct Sight {
    pub(super) scene: Rc<Scene>,
    pub(super) spread: Spread,
    pub(super) parts: Parts,
}

impl Sight {
    /// The places of all pieces, from the corner of the stage.
    pub(super) fn places(&self, stage: &str) -> Places<'_> {
        Places::new(&self.scene, stage, |key| self.spread.get(key).copied())
    }
}

impl<S: 'static> Link<S> {
    pub(super) fn get<'a>(&self, s: &'a S) -> &'a MarksState {
        (self.get)(s)
    }

    pub(super) fn get_mut<'a>(&self, s: &'a mut S) -> &'a mut MarksState {
        (self.get_mut)(s)
    }

    /// Whether the user can mark.
    pub(super) fn writes(&self, state: &MarksState) -> bool {
        self.emit.is_some() && state.writer.is_some()
    }

    pub(super) fn stage(&self) -> String {
        format!("{}/stage", self.key)
    }

    pub(super) fn content(&self) -> String {
        format!("{}/content", self.key)
    }

    pub(super) fn surface(&self) -> String {
        format!("{}/surface", self.key)
    }

    /// Asks the host for a change.
    pub(super) fn send(
        &self,
        s: &mut S,
        change: MarkChange,
        comment: Option<RequestId>,
        tx: &mut Tx,
    ) {
        if let Some(emit) = &self.emit {
            let request = self.get_mut(s).begin(change.clone(), comment);
            emit(s, MarkEvent::Change { request, change }, tx);
        }
    }

    /// Brings the place of a mark into view, and tells the host.
    pub(super) fn reveal(&self, s: &mut S, mark: &Id, tx: &mut Tx) {
        let found = self.get(s).book.get(mark);
        let spot = found.and_then(|mark| mark.spots.first()).cloned();
        if let Some(spot) = spot {
            let told = self.map.as_ref().map(Rc::clone);
            let shown = told.is_some_and(|map| map.reveal(s, &spot, tx));
            if !shown {
                self.scroll_to(s, &spot.anchor, tx);
            }
        }
        self.opened(s, mark, tx);
    }

    /// Tells the host which mark the user chose.
    pub(super) fn opened(&self, s: &mut S, mark: &Id, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, MarkEvent::Opened(mark.clone()), tx);
        }
    }

    fn scroll_to(&self, s: &S, anchor: &MarkAnchor, tx: &mut Tx) {
        let scene = Rc::clone(&self.get(s).scene);
        let at = match anchor {
            MarkAnchor::Whole => return,
            MarkAnchor::Element(name) => scene.named(name),
            anchor => self.parts(s, &scene).place(anchor),
        };
        // What has no key is found by the next element that has one.
        if let Some((scope, key)) = at.and_then(|at| scene.reach(at)) {
            tx.scroll_into_view_in(scope, key);
            return;
        }
        let part = self.map.as_ref().and_then(|map| map.part(s, anchor));
        match (part.as_ref().map(|part| &*part.keys), anchor) {
            (Some([.., scope, key]), _) => tx.scroll_into_view_in(scope.clone(), key.clone()),
            (Some([key]), _) => tx.scroll_into_view_in(self.content(), key.clone()),
            (_, MarkAnchor::Element(name)) => tx.scroll_into_view_in(self.content(), name.clone()),
            _ => {}
        }
    }

    pub(super) fn parts(&self, s: &S, scene: &Scene) -> Parts {
        let parts = self
            .map
            .as_ref()
            .map(|map| map.parts(s, &MarkShown { scene }));
        Parts::new(parts.unwrap_or_default(), scene)
    }

    pub(super) fn owner(&self, s: &S, key: &str, at: [f32; 2]) -> Option<super::map::MarkPart> {
        self.map.as_ref()?.owner(s, key, at)
    }

    /// Does something with what the view shows now.
    pub(super) fn sighted(
        &self,
        tx: &mut Tx,
        act: impl FnOnce(&Link<S>, &mut S, Sight, &mut Tx) + 'static,
    ) {
        let link = self.clone();
        tx.read_elements(move |s: &mut S, all, tx| {
            let (scene, mut spread) = Scene::read(&link.content(), all);
            let stage = link.stage();
            if let Some(own) = all.iter().find(|e| e.key.as_deref() == Some(&*stage)) {
                spread.insert(stage.into(), own.rect);
            }
            let parts = link.parts(s, &scene);
            let sight = Sight {
                scene: Rc::new(scene),
                spread,
                parts,
            };
            act(&link, s, sight, tx);
        });
    }

    /// Where a mark is, in all of its spots.
    fn stands(&self, s: &S, look: &Look<'_>, mark: &Mark) -> MarkStanding {
        let all = mark
            .spots
            .iter()
            .map(|spot| look.spot(spot, &Knows { link: self, s }));
        let (mut away, mut lost) = (false, false);
        for spotted in all {
            match spotted {
                // What scrolled out of sight has no box.
                Spotted::Here(boxes) if !boxes.is_empty() => return MarkStanding::Here,
                Spotted::Here(_) | Spotted::Away => away = true,
                Spotted::Lost => lost = true,
            }
        }
        if lost && !away {
            MarkStanding::Lost
        } else {
            MarkStanding::Away
        }
    }

    /// Looks at what the view has become, after it was built.
    fn watch(&self, s: &mut S, sight: Sight, tx: &mut Tx) {
        let state = self.get(s);
        let mut changed = state.scene != sight.scene;
        let standing = {
            let look = Look {
                places: sight.places(&self.stage()),
                parts: &sight.parts,
                known: &state.known,
                wants: std::cell::RefCell::default(),
                late: std::cell::Cell::default(),
            };
            let marks = state.book.marks().iter();
            let all = marks.map(|mark| (mark.id.clone(), self.stands(s, &look, mark)));
            all.collect()
        };
        let state = self.get_mut(s);
        if state.standing != standing || state.stale.get() {
            state.standing = standing;
            state.retell();
            changed = true;
        }
        let ready = state.draft.ready && state.wants.borrow().is_empty();
        let wants = state.take_wants();
        state.scene = Rc::clone(&sight.scene);
        if !wants.is_empty() {
            let link = self.clone();
            let done = move |s: &mut S, found, _: &mut Tx| link.get_mut(s).learn(found);
            measure::measure(wants, tx, Rc::new(done));
        } else if ready && !changed {
            tools::finish(self, s, &sight, tx);
            return;
        }
        let state = self.get_mut(s);
        if let Some((mark, writes)) = state.seeks.take() {
            let shown = state.list.show(&mark, tx);
            if writes && shown && state.listed {
                tx.focus(state.list.reply_key(&mark), true);
            } else {
                self.reveal(s, &mark, tx);
            }
            changed = true;
        }
        if !changed {
            let state = self.get(s);
            let late = state.late.get();
            if late > 0 {
                state.late.set(late - 1);
                self.sighted(tx, |link, s, sight, tx| link.watch(s, sight, tx));
            }
            tx.live_only();
        }
    }
}

/// A view on which the user can mark and comment everything: with numbered points, circles, lines
/// under words, colors and frames. The host stores the marks and does what a [`MarkEvent`] asks for
/// or not.
///
/// Every part of the view can be marked as it is. What scrolls in it needs an element with a key
/// that moves along, such as the rows of a list, so that the marks move along too.
///
/// ```
/// # use rune_kit_extended::model::base::Id;
/// # use rune_kit_extended::rune::{col, text};
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::marks::{MarkEvent, MarkLayer, MarksState};
/// struct App {
///     marks: MarksState,
/// }
/// let mut app = App {
///     marks: MarksState::new("marks"),
/// };
/// app.marks.set_user(Id::new("ada"), "Ada");
/// let mut layer = Vec::new();
/// let element = MarkLayer::new(|app: &App| &app.marks, |app: &mut App| &mut app.marks)
///     .on_event(|app, event, _| {
///         if let MarkEvent::Change { request, change } = event {
///             // Here the host stores the change, such as with `write_marks`.
///             let _ = (change, app.marks.done(request));
///         }
///     })
///     .over(col().key("page").child(text("Everything here can be marked.")))
///     .build(&app, &Kit::neutral(false), &mut layer);
/// ```
#[must_use = "build gives the element"]
pub struct MarkLayer<S> {
    link: Link<S>,
    content: El,
}

impl<S: 'static> MarkLayer<S> {
    /// The marks in the state that the host keeps.
    pub fn new(
        state: impl Fn(&S) -> &MarksState + 'static,
        state_mut: impl Fn(&mut S) -> &mut MarksState + 'static,
    ) -> MarkLayer<S> {
        MarkLayer {
            link: Link {
                key: "".into(),
                get: Rc::new(state),
                get_mut: Rc::new(state_mut),
                emit: None,
                map: None,
            },
            content: el(),
        }
    }

    /// Reports what the user did. Without it the marks can only be read.
    pub fn on_event(mut self, f: impl Fn(&mut S, MarkEvent, &mut Tx) + 'static) -> MarkLayer<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// Lets the view say what its parts are, so that marks remember them and not only keys.
    pub fn map(mut self, map: impl MarkMap<S> + 'static) -> MarkLayer<S> {
        self.link.map = Some(Rc::new(map));
        self
    }

    /// What can be marked. It gets the whole room.
    pub fn over(mut self, content: El) -> MarkLayer<S> {
        self.content = content;
        self
    }

    /// The element, which takes the size its parent gives it. An open menu goes into `layer`.
    pub fn build(mut self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = self.link.get(s);
        self.link.key = state.key.as_str().into();
        let link = &self.link;
        state.hear(kit);
        let layout = measures(kit);
        let works = !state.hidden && (state.tool.is_some() || !state.book.marks().is_empty());
        let builds = state.builds.get() + 1;
        state.builds.set(builds);
        let probe = (works || state.seeks.is_some()).then(|| {
            let link = link.clone();
            el().key(format!("{}/look/{builds}", link.key))
                .absolute(0.0, 0.0)
                .a11y_hidden()
                .on_mount(move |_: &mut S, tx: &mut Tx| {
                    tx.live_only();
                    let link = link.clone();
                    // The first answer may still be about the view before this one.
                    tx.read_elements(move |_: &mut S, _, tx| {
                        tx.live_only();
                        link.sighted(tx, |link, s, sight, tx| link.watch(s, sight, tx));
                    });
                })
        });
        let drawn = if works {
            self.drawn(s, state, kit)
        } else {
            Vec::new()
        };
        // What stands at the edge has its focus ring around it, and the stage would cut it off.
        let focus = &kit.ext::<Design>().state;
        let edge = focus.focus_width + focus.focus_offset;
        let stage = el()
            .key(link.stage())
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .self_stretch()
            .child(
                col()
                    .key(link.content())
                    .w_full()
                    .h_full()
                    .min_h(0.0)
                    .padding(edge)
                    .child(self.content),
            )
            .children(drawn)
            .children(probe);
        let stage = clipped(stage, 0.0);
        let wide = rune::memo::layout_size(&link.key).map_or(0.0, |[wide, _]| wide);
        let narrow = wide > 0.0 && wide < kit.ext::<Design>().breakpoint.medium;
        let list = state.listed.then(|| list(link, s, kit));
        let list = list.map(|list| {
            let room = el().key(format!("{}/list", link.key)).child(list);
            let line = layout.shape.line;
            let room = room.fill(kit.c.bg_base).border(line, kit.c.border_base);
            let room = room.px(layout.space.group).py(layout.space.related);
            if narrow {
                room.self_stretch().h(layout.size.touch * LOW)
            } else {
                room.self_stretch().w(layout.size.touch * WIDE)
            }
        });
        let body = if narrow { col() } else { row() };
        let bar = (!state.bare).then(|| bar::bar(link, state, kit, layer));
        col()
            .key(link.key.to_string())
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .children(bar)
            .children(failed(link, state, kit))
            .child(
                body.grow(1.0)
                    .self_stretch()
                    .min_w(0.0)
                    .min_h(0.0)
                    .child(stage)
                    .children(list),
            )
    }

    /// The marks over the content, and above them what takes the pointer while a tool is used.
    fn drawn(&self, s: &S, state: &MarksState, kit: &Kit) -> Vec<El> {
        let link = &self.link;
        let scene = Rc::clone(&state.scene);
        let parts = link.parts(s, &scene);
        let look = Look {
            places: Places::new(&scene, &link.stage(), in_window),
            parts: &parts,
            known: &state.known,
            wants: std::cell::RefCell::default(),
            late: std::cell::Cell::default(),
        };
        let placed = draw::placed(state, &look, &Knows { link, s });
        let mut out = draw::marks(state, &placed, kit);
        out.extend(draw::draft(state, &look, kit));
        out.extend(state.tool.map(|tool| tools::surface(link, tool, kit)));
        // The signs of the marks stay above the surface, so that they open while a tool is used.
        out.extend(draw::signs(link, state, &placed, &look, kit));
        state.wants.replace(look.wants.take());
        state.late.set(if look.late.get() { LOOKS } else { 0 });
        out
    }
}

/// The size of the room for the comments, in heights of a control for a finger.
const WIDE: f32 = 6.5;
const LOW: f32 = 5.5;

fn list<S: 'static>(link: &Link<S>, s: &S, kit: &Kit) -> El {
    let (get, get_mut) = (Rc::clone(&link.get), Rc::clone(&link.get_mut));
    let comments = Comments::new(
        move |s: &S| &get(s).list,
        move |s: &mut S| &mut get_mut(s).list,
    );
    let own = link.clone();
    let comments = if link.writes(link.get(s)) {
        comments.on_event(move |s, event, tx| talk::heard(&own, s, event, tx))
    } else {
        comments
    };
    comments.build(s, &talk::worded(kit))
}

/// Why the host could not do something.
fn failed<S: 'static>(link: &Link<S>, state: &MarksState, kit: &Kit) -> Option<El> {
    let messages = kit.ext::<MarkMessages>();
    let layout = measures(kit);
    let words = brief(fill(
        &messages.failed,
        &[("reason", state.failed.as_ref()?)],
    ));
    let own = link.clone();
    let dismiss = Button::new(messages.dismiss.clone())
        .variant(ButtonVariant::Ghost)
        .press_on_return(true)
        .on_press(move |s: &mut S, _: &mut Tx| own.get_mut(s).failed = None)
        .build(kit)
        .key(format!("{}/dismiss", link.key));
    Some(
        row()
            .key(format!("{}/failed", link.key))
            .self_stretch()
            .items_center()
            .gap(layout.space.related)
            .px(layout.space.group)
            .child(
                text(words.clone())
                    .readable(kit)
                    .role("alert")
                    .label(words)
                    .font(caption(kit))
                    .color(kit.c.danger.fg)
                    .wrap()
                    .grow(1.0)
                    .w(0.0),
            )
            .child(dismiss),
    )
}
