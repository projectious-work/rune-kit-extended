//! `SceneView2`: a 2D scene.

use std::rc::Rc;

use rune::{Cx, Drag, El, Key, KeyEvent, MagnifyEvent, Phase, PointerEvent, Tx, WheelEvent};
use rune_kit::{Kit, glyphs};
use rune_kit_extended::model::base::Id;

use super::SceneState2;
use super::base::{Base, Ready, Row, SceneEvent, messages, ready};
use super::parts;
use super::state::{Hold2, Moving};
use crate::draw::flat::{Drawing2, Look2};
use crate::flat::{Camera2, Object2, Scene2};
use crate::stage::{Drawing, Print, SCENE_MARK, Stage};
use crate::tone::SceneTokens;

/// How far a pointer moves before a press becomes a drag, in points.
pub(super) const SLOP: f32 = 4.0;
/// How far a press may miss an object, with a mouse and with a finger, in points.
pub(super) const NEAR: [f32; 2] = [3.0, 14.0];
/// One step of the zoom buttons and keys.
pub(super) const ZOOM: f32 = 1.25;
/// How far an arrow key moves the look, in points.
const PAN: f32 = 44.0;
/// The most names that stand in a scene at once.
pub(super) const NAMES: usize = 200;

/// A 2D scene with its camera, a toolbar and a list of its objects.
///
/// Give it room to grow into: it takes the size its parent gives it.
#[must_use = "build gives the element"]
pub struct SceneView2<S> {
    link: Link<S>,
    hud: Vec<El>,
    toolbar: bool,
}

struct Link<S> {
    base: Base<S, 2>,
    scene: fn(&S) -> &Scene2,
    get: fn(&S) -> &SceneState2,
    get_mut: fn(&mut S) -> &mut SceneState2,
    /// Points between the whole scene and the edge.
    margin: f32,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            base: self.base.clone(),
            ..*self
        }
    }
}

impl<S: 'static> Link<S> {
    /// The camera that counts now and the size of the canvas.
    fn look(&self, s: &S) -> (Camera2, [f32; 2]) {
        let state = (self.get)(s);
        let size = state.shared.size();
        let whole = || match (self.scene)(s).bounds() {
            Some(bounds) => Camera2::fit(bounds, size, self.margin),
            None => Camera2::default(),
        };
        (state.camera.unwrap_or_else(whole), size)
    }

    fn change_camera(&self, s: &mut S, tx: &mut Tx, with: impl FnOnce(&mut Camera2, [f32; 2])) {
        let (mut camera, size) = self.look(s);
        with(&mut camera, size);
        (self.get_mut)(s).camera = Some(camera);
        tx.instant();
    }

    fn zoom(&self, s: &mut S, factor: f32, tx: &mut Tx) {
        self.change_camera(s, tx, |camera, size| {
            camera.zoom_at([size[0] / 2.0, size[1] / 2.0], factor, size);
        });
    }

    fn hit<'a>(&self, s: &'a S, at: [f32; 2], touch: bool) -> Option<&'a Object2> {
        let (camera, size) = self.look(s);
        let near = NEAR[usize::from(touch)] / camera.zoom;
        (self.scene)(s).pick(camera.to_scene(at, size), near)
    }

    fn drag(&self, s: &mut S, d: &Drag, kit: &Kit, tx: &mut Tx) {
        let at = [d.x, d.y];
        match d.phase {
            Phase::Down => {
                let hit = self.hit(s, at, d.touch);
                let movable = hit.filter(|o| o.movable).map(|o| o.id.clone());
                (self.get_mut)(s).hold = Hold2::Pressed(movable);
            }
            Phase::Move => self.drag_on(s, d, tx),
            Phase::Up => {
                let hold = std::mem::take(&mut (self.get_mut)(s).hold);
                if d.cancelled() {
                    return;
                }
                match hold {
                    Hold2::Pressed(_) => self.press(s, d, kit, tx),
                    Hold2::Move(Moving { id, from, to }) if from != to => {
                        self.base.send(s, SceneEvent::Moved { id, from, to }, tx);
                    }
                    _ => {}
                }
            }
        }
    }

    fn drag_on(&self, s: &mut S, d: &Drag, tx: &mut Tx) {
        let at = [d.x, d.y];
        let (camera, size) = self.look(s);
        if let Hold2::Pressed(movable) = &(self.get)(s).hold {
            if d.dx.hypot(d.dy) < SLOP {
                return;
            }
            let start = [d.start_x, d.start_y];
            let object = movable.as_ref().and_then(|id| (self.scene)(s).get(id));
            let hold = match object {
                Some(object) => Hold2::Move(Moving {
                    id: object.id.clone(),
                    from: object.at,
                    to: object.at,
                }),
                None => Hold2::Pan(start),
            };
            (self.get_mut)(s).hold = hold;
        }
        tx.instant();
        let state = (self.get_mut)(s);
        match &mut state.hold {
            Hold2::Pan(last) => {
                let mut camera = camera;
                camera.pan([last[0] - at[0], last[1] - at[1]]);
                *last = at;
                state.camera = Some(camera);
            }
            Hold2::Move(moving) => {
                // The place under the pointer stays the same part of the object.
                let start = camera.to_scene([d.start_x, d.start_y], size);
                let now = camera.to_scene(at, size);
                moving.to = [
                    moving.from[0] + now[0] - start[0],
                    moving.from[1] + now[1] - start[1],
                ];
                // The look must not follow an object that leaves the whole scene.
                state.camera = Some(camera);
            }
            _ => {}
        }
    }

    /// A press without a drag.
    fn press(&self, s: &mut S, d: &Drag, kit: &Kit, tx: &mut Tx) {
        let at = [d.x, d.y];
        let (camera, size) = self.look(s);
        let hit = self.hit(s, at, d.touch);
        let hit = hit.map(|object| (object.id.clone(), object.name.clone()));
        let mods = tx.mods();
        let more = mods.shift || mods.cmd || mods.ctrl;
        self.base.choose(s, hit.clone(), more, &messages(kit), tx);
        let Some((id, _)) = hit else {
            return;
        };
        let at = camera.to_scene(at, size);
        let opened = id.clone();
        self.base
            .send(s, SceneEvent::Pressed { id, at, part: 0 }, tx);
        if d.clicks == 2 {
            self.base.send(s, SceneEvent::Opened(opened), tx);
        }
    }

    fn key(&self, s: &mut S, event: &KeyEvent, kit: &Kit, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl {
            return false;
        }
        let way = match &event.key {
            Key::Left => [-1.0, 0.0],
            Key::Right => [1.0, 0.0],
            Key::Up => [0.0, -1.0],
            Key::Down => [0.0, 1.0],
            Key::Text(t) if t == "+" || t == "=" => {
                self.zoom(s, ZOOM, tx);
                return true;
            }
            Key::Text(t) if t == "-" => {
                self.zoom(s, 1.0 / ZOOM, tx);
                return true;
            }
            Key::Text(t) if t == "0" => {
                (self.get_mut)(s).camera = None;
                return true;
            }
            Key::Enter => {
                let Some(id) = (self.get)(s).shared.current.clone() else {
                    return false;
                };
                self.base.send(s, SceneEvent::Opened(id), tx);
                return true;
            }
            Key::Escape if !(self.get)(s).shared.selection.is_empty() => {
                self.base.choose(s, None, false, &messages(kit), tx);
                return true;
            }
            _ => return false,
        };
        if mods.alt {
            return self.nudge(s, way, tx);
        }
        self.change_camera(s, tx, |camera, _| camera.pan(way.map(|n| n * PAN)));
        true
    }

    /// Asks to move the selected object by one step.
    fn nudge(&self, s: &mut S, way: [f32; 2], tx: &mut Tx) -> bool {
        let (camera, _) = self.look(s);
        let scene = (self.scene)(s);
        let state = (self.get)(s);
        let current = state.shared.current.as_ref();
        let current = current.filter(|id| state.shared.selection.contains(id));
        let Some(object) = current.and_then(|id| scene.get(id)).filter(|o| o.movable) else {
            return false;
        };
        let step = scene.grid_distance().unwrap_or(10.0 / camera.zoom);
        let (id, from) = (object.id.clone(), object.at);
        let to = [from[0] + way[0] * step, from[1] + way[1] * step];
        self.base.send(s, SceneEvent::Moved { id, from, to }, tx);
        true
    }

    fn input(&self, canvas: El, kit: &Kit) -> El {
        let of = || (self.clone(), kit.clone());
        let ((drag, drag_kit), (keys, key_kit)) = (of(), of());
        let (hover, leave, wheel, pinch, resize) = (
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
        );
        canvas
            .on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                (resize.get_mut)(s).shared.size = [width, height];
            })
            .on_pointer_move_local(move |s: &mut S, p: PointerEvent, tx| {
                if !p.pressing {
                    let id = hover.hit(s, [p.x, p.y], false).map(|o| o.id.clone());
                    let state = (hover.get_mut)(s);
                    if state.shared.hover != id {
                        state.shared.hover = id;
                        tx.instant();
                    }
                }
            })
            .on_hover_change(move |s: &mut S, inside, _| {
                if !inside {
                    (leave.get_mut)(s).shared.hover = None;
                }
            })
            .on_drag(move |s: &mut S, d: &mut Drag, tx| drag.drag(s, d, &drag_kit, tx))
            .on_wheel(move |s: &mut S, e: WheelEvent, tx| {
                if !takes_wheel(&(wheel.get)(s).shared.key, &e, tx) {
                    return false;
                }
                wheel.change_camera(s, tx, |camera, _| camera.pan([-e.dx, -e.dy]));
                true
            })
            .on_magnify(move |s: &mut S, e: MagnifyEvent, tx| {
                pinch.change_camera(s, tx, |camera, size| {
                    camera.zoom_at([e.x, e.y], 1.0 + e.delta, size);
                });
                true
            })
            .on_key(move |s: &mut S, event, tx| keys.key(s, event, &key_kit, tx))
    }

    fn tools(&self, s: &S, kit: &Kit) -> El {
        let texts = messages(kit);
        let state = (self.get)(s);
        let key = &state.shared.key;
        let (closer, away, whole, open) = (self.clone(), self.clone(), self.get_mut, self.get_mut);
        let zoom = vec![
            parts::sign(
                kit,
                &glyphs::MINUS,
                &texts.zoom_out,
                format!("{key}/out"),
                move |s: &mut S, tx| away.zoom(s, 1.0 / ZOOM, tx),
            ),
            parts::sign(
                kit,
                &glyphs::PLUS,
                &texts.zoom_in,
                format!("{key}/in"),
                move |s: &mut S, tx| closer.zoom(s, ZOOM, tx),
            ),
            parts::word(
                kit,
                &texts.fit,
                format!("{key}/fit"),
                None,
                move |s: &mut S, _| whole(s).camera = None,
            ),
        ];
        let list = parts::word(
            kit,
            &texts.objects,
            format!("{key}/objects"),
            Some(state.shared.list),
            move |s: &mut S, _| {
                let shared = &mut open(s).shared;
                shared.list = !shared.list;
            },
        );
        let groups = vec![parts::group(kit, zoom).child(list)];
        parts::toolbar(key, &texts.tools, kit, groups)
    }

    /// The names of the objects that have one in the scene, and of the one under the pointer.
    fn names(&self, s: &S, kit: &Kit, tokens: &SceneTokens) -> Vec<El> {
        let (camera, size) = self.look(s);
        let state = (self.get)(s);
        let hover = state.shared.hover.as_ref();
        let scene = (self.scene)(s);
        // The name under the pointer comes first, the others where there is room.
        let under = hover.and_then(|id| scene.get(id));
        let labelled = scene.labelled().filter(|o| hover != Some(&o.id));
        let mut room = parts::Room::new(kit);
        under
            .into_iter()
            .chain(labelled)
            .filter_map(|object| {
                let at = match &state.hold {
                    Hold2::Move(moving) if moving.id == object.id => moving.to,
                    _ => object.at,
                };
                let [left, _, right, bottom] = object.bounds();
                let (dx, dy) = (at[0] - object.at[0], at[1] - object.at[1]);
                let [x, y] = camera.to_view([(left + right) / 2.0 + dx, bottom + dy], size);
                let inside = (0.0..=size[0]).contains(&x) && (0.0..=size[1]).contains(&y);
                let place = [x, y + 6.0];
                (inside && room.take(&object.name, place))
                    .then(|| parts::name_at(kit, tokens, &object.name, place))
            })
            .take(NAMES)
            .collect()
    }

    fn drawing(&self, s: &S, tokens: &SceneTokens) -> [f32; 4] {
        let (camera, size) = self.look(s);
        let (scene, state) = ((self.scene)(s), (self.get)(s));
        let shared = &state.shared;
        let moved = match &state.hold {
            Hold2::Move(moving) => Some((&moving.id, moving.to)),
            _ => None,
        };
        let mut print = tokens
            .print(Print::new())
            .number(scene.revision())
            .floats(&[camera.center[0], camera.center[1], camera.zoom])
            .floats(&size)
            .text(shared.hover.as_ref().map_or("", Id::as_str))
            .number(shared.selection.len() as u64);
        for id in &shared.selection {
            print = print.text(id.as_str());
        }
        if let Some((id, at)) = moved {
            print = print.text(id.as_str()).floats(&at);
        }
        self.base.stage.show(&shared.key, print.end(), |old| {
            let old = match &old {
                Some(Drawing::Flat(old)) => Some(&**old),
                _ => None,
            };
            let look = Look2 {
                scene,
                camera,
                size,
                selection: &shared.selection,
                hover: shared.hover.as_ref(),
                moved,
                tokens,
            };
            Drawing::Flat(Rc::new(Drawing2::new(&look, old)))
        })
    }

    fn canvas(&self, s: &S, kit: &Kit, can: Ready, hud: Vec<El>) -> El {
        let tokens = kit.ext::<SceneTokens>();
        let key = &(self.get)(s).shared.key;
        let mut canvas = parts::pane(kit, &tokens)
            .key(format!("{key}/canvas"))
            .role("group")
            .label(self.base.name.clone())
            .focusable(true);
        if can != Ready::Yes {
            return canvas.child(parts::missing(key, kit, &messages(kit), can));
        }
        let picture = rune::effect(SCENE_MARK)
            .effect_data(self.drawing(s, &tokens))
            .effect_fallback(tokens.background)
            .radius(parts::measures(kit).inner())
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .a11y_hidden();
        canvas = canvas.child(picture).children(self.names(s, kit, &tokens));
        self.input(canvas, kit).children(hud)
    }
}

/// Whether the wheel belongs to the scene and not to the page around it: the focus is inside the
/// view or a modifier key is held.
pub(super) fn takes_wheel(key: &str, e: &WheelEvent, tx: &mut Tx) -> bool {
    let mods = e.mods;
    mods.shift || mods.cmd || mods.ctrl || mods.alt || tx.focus_within(key)
}

impl<S: 'static> SceneView2<S> {
    /// The view named `name` to assistive technology. `stage` is the one whose painter the host
    /// installed; `scene`, `get` and `get_mut` find the scene and the state of the view.
    pub fn new(
        name: impl Into<String>,
        stage: &Stage,
        scene: fn(&S) -> &Scene2,
        get: fn(&S) -> &SceneState2,
        get_mut: fn(&mut S) -> &mut SceneState2,
    ) -> SceneView2<S> {
        let row = move |s: &S, at: usize| {
            let object = scene(s).objects().get(at)?;
            Some(Row {
                id: object.id.clone(),
                name: object.name.clone(),
                short: None,
                state: object.state.clone(),
                tone: object.tone,
            })
        };
        SceneView2 {
            link: Link {
                base: Base {
                    name: name.into(),
                    stage: stage.clone(),
                    shared: Rc::new(move |s| &get(s).shared),
                    shared_mut: Rc::new(move |s| &mut get_mut(s).shared),
                    row: Rc::new(row),
                    place: Rc::new(move |s, id| scene(s).place_of(id)),
                    enter: Rc::new(|_, _| None),
                    emit: None,
                },
                scene,
                get,
                get_mut,
                margin: 0.0,
            },
            hud: Vec::new(),
            toolbar: true,
        }
    }

    /// Reports what people do.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, SceneEvent<2>, &mut Tx) + 'static,
    ) -> SceneView2<S> {
        self.link.base.emit = Some(Rc::new(f));
        self
    }

    /// Puts an element of the host over the scene, such as the score of a game. It places itself,
    /// for example with `absolute`, and gets its own presses.
    pub fn hud(mut self, element: El) -> SceneView2<S> {
        self.hud.push(element);
        self
    }

    /// Hides the toolbar. The keys still work; offer the list of the objects in another way.
    pub fn without_toolbar(mut self) -> SceneView2<S> {
        self.toolbar = false;
        self
    }

    /// The element.
    pub fn build(mut self, s: &S, cx: &Cx<S>, kit: &Kit) -> El {
        self.link.margin = parts::measures(kit).space.section;
        let link = &self.link;
        let state = (link.get)(s);
        let can = ready(&link.base.stage, cx, false);
        let list = (state.shared.list || can != Ready::Yes).then(|| {
            let objects = (link.scene)(s).objects().iter();
            let listed = (0_u32..).zip(objects).filter(|(_, o)| o.choosable);
            link.base
                .list(s, kit, listed.map(|(at, _)| at).collect(), None)
        });
        let tools = self.toolbar.then(|| link.tools(s, kit));
        let canvas = link.canvas(s, kit, can, self.hud);
        parts::frame(
            &state.shared.key,
            kit,
            tools.into_iter().collect(),
            canvas,
            list,
            None,
        )
    }
}
