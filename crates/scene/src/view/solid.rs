//! `SceneView3`: a 3D scene.

mod chart;
mod input;
mod toolbar;

use std::rc::Rc;

use rune::{Cx, El, Tx};
use rune_kit::Kit;
use rune_kit_extended::model::base::Id;

use super::SceneState3;
use super::base::{Base, Ready, Row, SceneEvent, messages, ready};
use super::flat::NAMES;
use super::messages::fill;
use super::parts;
use super::state::Hold3;
use crate::chart::Chart3;
use crate::draw::solid::{Drawing3, Look3};
use crate::solid::{Camera3, Lens, Object3, Scene3};
use crate::stage::{Drawing, Print, SCENE_MARK, Stage};
use crate::tone::SceneTokens;
use crate::tools::{Axis, Handles, Measuring, handles};

/// What a press on the canvas of a 3D scene does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    /// Selects; dragging turns the scene.
    #[default]
    Turn,
    /// Selects; dragging moves the look.
    Pan,
    /// Selects; dragging an arrow asks to move the selected object along an axis.
    Move,
    /// Measures between two places.
    Measure,
    /// Selects; dragging turns the head of the camera, and the keys go through the scene.
    Fly,
}

/// A 3D scene with its camera, a toolbar and a list of its objects.
///
/// Give it room to grow into: it takes the size its parent gives it.
#[must_use = "build gives the element"]
pub struct SceneView3<S> {
    link: Link<S>,
    hud: Vec<El>,
    toolbar: bool,
}

/// Writes a length for people.
type Lengths = Rc<dyn Fn(f32) -> String>;

struct Link<S> {
    base: Base<S, 3>,
    scene: Rc<dyn Fn(&S) -> &Scene3>,
    /// The chart that the scene shows, if it is one.
    chart: Option<fn(&S) -> &Chart3>,
    get: fn(&S) -> &SceneState3,
    get_mut: fn(&mut S) -> &mut SceneState3,
    /// Points between the whole scene and the edge.
    margin: f32,
    lengths: Lengths,
    /// Whether the tools that move, measure and cut are there.
    tools: bool,
    /// Whether the tool that flies is there.
    flies: bool,
    /// Whether only the host moves the camera.
    guided: bool,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            base: self.base.clone(),
            scene: Rc::clone(&self.scene),
            lengths: Rc::clone(&self.lengths),
            ..*self
        }
    }
}

/// How long the arrows of the move tool are, in points.
const ARROW: f32 = 76.0;

impl<S: 'static> Link<S> {
    /// The camera that counts now and the size of the canvas.
    fn look(&self, s: &S) -> (Camera3, [f32; 2]) {
        let state = (self.get)(s);
        let size = state.shared.size();
        let mut camera = state.camera;
        if state.fitting
            && let Some(bounds) = self.bounds(s)
        {
            camera.fit(bounds, size, self.margin);
        }
        (camera, size)
    }

    /// The box that the whole look shows.
    fn bounds(&self, s: &S) -> Option<[[f32; 3]; 2]> {
        match self.chart {
            Some(chart) => Some(chart(s).frame()),
            None => (self.scene)(s).bounds(),
        }
    }

    /// The selected object that people can move.
    fn movable<'a>(&self, s: &'a S) -> Option<&'a Object3> {
        let shared = &(self.get)(s).shared;
        let current = shared.current.as_ref();
        let current = current.filter(|id| shared.selection.contains(id))?;
        (self.scene)(s).get(current).filter(|o| o.movable)
    }

    /// The arrows of the move tool, and the one that is held.
    fn handles(&self, s: &S) -> Option<(Handles, Option<Axis>)> {
        let state = (self.get)(s);
        if state.tool != Tool::Move {
            return None;
        }
        let object = self.movable(s)?;
        let (camera, size) = self.look(s);
        let (at, held) = match &state.hold {
            Hold3::Move(moving, axis, _) => (moving.to, Some(*axis)),
            _ => (object.at, None),
        };
        Some((handles(at, ARROW, &camera, size), held))
    }

    fn drawing(&self, s: &S, tokens: &SceneTokens) -> [f32; 4] {
        let (camera, size) = self.look(s);
        let (scene, state) = ((self.scene)(s), (self.get)(s));
        let shared = &state.shared;
        let moved = match &state.hold {
            Hold3::Move(moving, ..) => Some((&moving.id, moving.to)),
            _ => None,
        };
        let arrows = self.handles(s);
        let place = camera.place();
        let colors = tokens.print(Print::new());
        let mut print = colors
            .number(scene.revision())
            .floats(&place)
            .floats(&camera.target)
            .floats(&[camera.around, camera.lean, camera.unit(size)])
            .number(u64::from(camera.lens == Lens::Parallel))
            .floats(&size)
            .floats(&state.section.map_or([0.0; 4], |section| section.plane()))
            .number(match state.measuring {
                Measuring::Empty => 0,
                Measuring::Started(_) => 1,
                Measuring::Done(_) => 2,
            })
            .floats(&state.measuring.from().unwrap_or_default())
            .floats(&state.measuring.done().map_or([0.0; 3], |done| done.to))
            .text(shared.hover.as_ref().map_or("", Id::as_str))
            .number(shared.selection.len() as u64);
        for id in &shared.selection {
            print = print.text(id.as_str());
        }
        if let Some((arrows, held)) = arrows {
            print = print
                .floats(&arrows.from)
                .number(held.map_or(9, |axis| axis.index() as u64));
        }
        self.base.stage.show(&shared.key, print.end(), |old| {
            let look = Look3 {
                scene,
                camera,
                size,
                selection: &shared.selection,
                hover: shared.hover.as_ref(),
                moved,
                section: state.section,
                measuring: state.measuring,
                handles: arrows,
                tokens,
                colors: colors.end(),
            };
            let old = match old {
                Some(Drawing::Solid(old)) => Some(old),
                _ => None,
            };
            Drawing::Solid(Rc::new(Drawing3::new(&look, old)))
        })
    }

    /// Names of objects, notes, and the letters of the arrows.
    fn words(&self, s: &S, kit: &Kit, tokens: &SceneTokens) -> Vec<El> {
        let (camera, size) = self.look(s);
        let (scene, state) = ((self.scene)(s), (self.get)(s));
        let hover = state.shared.hover.as_ref();
        let inside = |[x, y]: [f32; 2]| {
            let fits = (0.0..=size[0]).contains(&x) && (0.0..=size[1]).contains(&y);
            fits.then_some([x, y])
        };
        let shows = |at: [f32; 3]| state.section.is_none_or(|section| section.keeps(at));
        // The name under the pointer comes first, the others where there is room, nearest first.
        let under = hover.and_then(|id| scene.get(id));
        let labelled = scene.labelled().filter(|o| hover != Some(&o.id));
        let from = camera.place();
        let far = |o: &Object3| (0..3).map(|i| (o.at[i] - from[i]).powi(2)).sum::<f32>();
        let mut labelled: Vec<&Object3> = labelled.collect();
        labelled.sort_by(|a, b| far(a).total_cmp(&far(b)));
        let mut room = parts::Room::new(kit);
        let names = under.into_iter().chain(labelled).filter_map(|object| {
            let [low, high] = object.bounds();
            // Below the lowest corner that the view shows of the box around the object.
            let mut lowest: Option<[f32; 2]> = None;
            for corner in 0..8_u8 {
                let pick = |axis: usize| {
                    let side = if corner >> axis & 1 == 0 { low } else { high };
                    side.get(axis).copied().unwrap_or(0.0)
                };
                let point = camera.to_view([pick(0), pick(1), pick(2)], size)?;
                if lowest.is_none_or(|lowest| point[1] > lowest[1]) {
                    lowest = Some(point);
                }
            }
            let middle = std::array::from_fn(|axis| (low[axis] + high[axis]) / 2.0);
            let at = camera.to_view(middle, size)?;
            let point = inside([at[0], lowest?[1]]).filter(|_| shows(middle))?;
            let place = [point[0], point[1] + 4.0];
            let fits = room.take(&object.name, place);
            fits.then(|| parts::name_at(kit, tokens, &object.name, place))
        });
        let notes = scene.notes().iter().filter_map(|note| {
            let at = camera.to_view(note.at, size).and_then(inside)?;
            Some(parts::note_at(kit, kit.c.text_muted, &note.text, at))
        });
        let mut words: Vec<El> = names.take(NAMES).chain(notes.take(NAMES)).collect();
        if let Some((arrows, _)) = self.handles(s) {
            words.extend(Axis::ALL.into_iter().filter_map(|axis| {
                let [x, y] = camera.to_view(arrows.end(axis), size)?;
                let from = camera.to_view(arrows.from, size)?;
                let (dx, dy) = (x - from[0], y - from[1]);
                let beyond = 14.0 / dx.hypot(dy).max(1.0);
                let at = inside([x + dx * beyond, y + dy * beyond])?;
                Some(parts::note_at(kit, tokens.label, axis.letter(), at))
            }));
        }
        words
    }

    /// The help or the result of the tool in use.
    fn status(&self, s: &S, kit: &Kit) -> Option<String> {
        if let Some(words) = self.reading(s) {
            return Some(words);
        }
        let (texts, state) = (messages(kit), (self.get)(s));
        match (state.tool, state.measuring) {
            (Tool::Measure, Measuring::Empty) => Some(texts.measure_first),
            (Tool::Measure, Measuring::Started(_)) => Some(texts.measure_second),
            (Tool::Measure, Measuring::Done(done)) => {
                let [x, y, z] = done.along().map(|n| (self.lengths)(n));
                let distance = (self.lengths)(done.distance());
                let values = [("distance", &*distance), ("x", &x), ("y", &y), ("z", &z)];
                Some(fill(&texts.measured, &values))
            }
            (Tool::Move, _) if self.movable(s).is_none() => Some(texts.move_first),
            (Tool::Move, _) => Some(texts.move_how),
            (Tool::Fly, _) if !self.guided => Some(texts.fly_how),
            _ => None,
        }
    }

    fn canvas(&self, s: &S, kit: &Kit, can: Ready, hud: Vec<El>) -> El {
        let tokens = kit.ext::<SceneTokens>();
        let key = &(self.get)(s).shared.key;
        let canvas = parts::pane(kit, &tokens)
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
        let space = parts::measures(kit).space;
        let status = self.status(s, kit).map(|words| {
            parts::status(key, kit, &tokens, &words, (self.get)(s).shared.size()[0])
                .label(words)
                .absolute(space.related, space.related)
        });
        let canvas = canvas
            .child(picture)
            .children(self.words(s, kit, &tokens))
            .children(self.scales(s, kit))
            .children(self.markers(s, kit, &tokens));
        self.input(canvas, kit).children(status).children(hud)
    }
}

impl<S: 'static> SceneView3<S> {
    /// The view named `name` to assistive technology. `stage` is the one whose painter the host
    /// installed; `scene`, `get` and `get_mut` find the scene and the state of the view.
    pub fn new(
        name: impl Into<String>,
        stage: &Stage,
        scene: fn(&S) -> &Scene3,
        get: fn(&S) -> &SceneState3,
        get_mut: fn(&mut S) -> &mut SceneState3,
    ) -> SceneView3<S> {
        SceneView3::with(name.into(), stage, Rc::new(scene), get, get_mut)
    }

    fn with(
        name: String,
        stage: &Stage,
        scene: Rc<dyn Fn(&S) -> &Scene3>,
        get: fn(&S) -> &SceneState3,
        get_mut: fn(&mut S) -> &mut SceneState3,
    ) -> SceneView3<S> {
        let (of_rows, of_places) = (Rc::clone(&scene), Rc::clone(&scene));
        let row = move |s: &S, at: usize| {
            let object = of_rows(s).objects().get(at)?;
            Some(Row {
                id: object.id.clone(),
                name: object.name.clone(),
                short: None,
                state: object.state.clone(),
                tone: object.tone,
            })
        };
        SceneView3 {
            link: Link {
                base: Base {
                    name,
                    stage: stage.clone(),
                    shared: Rc::new(move |s| &get(s).shared),
                    shared_mut: Rc::new(move |s| &mut get_mut(s).shared),
                    row: Rc::new(row),
                    place: Rc::new(move |s, id| of_places(s).place_of(id)),
                    enter: Rc::new(|_, _| None),
                    emit: None,
                },
                scene,
                chart: None,
                get,
                get_mut,
                margin: 0.0,
                lengths: Rc::new(|length| format!("{length:.2}")),
                tools: false,
                flies: false,
                guided: false,
            },
            hud: Vec::new(),
            toolbar: true,
        }
    }

    /// With the tool for measuring, Enter on an object takes its middle, so that nobody needs a
    /// pointer for it. What the section cuts away has no place.
    fn measure_by_key(&mut self) {
        let link = &self.link;
        let (scene, get, get_mut) = (Rc::clone(&link.scene), link.get, link.get_mut);
        self.link.base.enter = Rc::new(move |s, id| {
            let state = get(s);
            if state.tool != Tool::Measure {
                return None;
            }
            let [low, high] = scene(s).get(id)?.bounds();
            let middle = std::array::from_fn(|i| f32::midpoint(low[i], high[i]));
            if state.section.is_some_and(|section| !section.keeps(middle)) {
                return Some(None);
            }
            let done = get_mut(s).measuring.take(middle);
            Some(done.map(SceneEvent::Measured))
        });
    }

    /// Reports what people do.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, SceneEvent<3>, &mut Tx) + 'static,
    ) -> SceneView3<S> {
        self.link.base.emit = Some(Rc::new(f));
        self
    }

    /// Offers the tools that move, measure and cut the scene open.
    pub fn tools(mut self) -> SceneView3<S> {
        self.link.tools = true;
        self
    }

    /// Offers the tool that flies through the scene, and chooses nothing yet
    /// ([`SceneState3::set_tool`] with [`Tool::Fly`] does).
    pub fn flying(mut self) -> SceneView3<S> {
        self.link.flies = true;
        self
    }

    /// Leaves the camera to the host alone, for example to follow a figure. People can still choose
    /// objects.
    pub fn guided(mut self) -> SceneView3<S> {
        self.link.guided = true;
        self
    }

    /// Writes lengths in the host's way, such as "1.20 m", instead of with two decimals.
    pub fn format_length(mut self, format: impl Fn(f32) -> String + 'static) -> SceneView3<S> {
        self.link.lengths = Rc::new(format);
        self
    }

    /// Puts an element of the host over the scene, such as a legend. It places itself, for example
    /// with `absolute`, and gets its own presses.
    pub fn hud(mut self, element: El) -> SceneView3<S> {
        self.hud.push(element);
        self
    }

    /// Hides the toolbar. The keys still work; offer the list of the objects in another way.
    pub fn without_toolbar(mut self) -> SceneView3<S> {
        self.toolbar = false;
        self
    }

    /// The element.
    pub fn build(mut self, s: &S, cx: &Cx<S>, kit: &Kit) -> El {
        self.measure_by_key();
        let layout = parts::measures(kit);
        self.link.margin = match self.link.chart {
            // Room for the numbers and the names of the axes.
            Some(_) => layout.caption.line_height * 3.5,
            None => layout.space.section,
        };
        let link = &self.link;
        let state = (link.get)(s);
        let can = ready(&link.base.stage, cx, true);
        let list = (state.shared.list || can != Ready::Yes).then(|| {
            let objects = (link.scene)(s).objects().iter();
            let listed = (0_u32..).zip(objects).filter(|(_, o)| o.choosable);
            let listed = match link.chart {
                // A chart has at most a million values.
                Some(chart) => (0..chart(s).len() as u32).collect(),
                None => listed.map(|(at, _)| at).collect(),
            };
            link.base
                .list(s, kit, listed, link.chart.map(|chart| chart(s).head()))
        });
        let mut tools = Vec::new();
        if self.toolbar && can == Ready::Yes {
            tools.push(link.toolbar(s, kit));
            tools.extend(link.section_bar(s, kit));
        }
        let canvas = link.canvas(s, kit, can, self.hud);
        parts::frame(
            &state.shared.key,
            kit,
            tools,
            canvas,
            list,
            link.legend(s, kit),
        )
    }
}
