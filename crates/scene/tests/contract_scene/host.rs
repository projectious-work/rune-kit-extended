//! A host as an application would write it: one window with one scene, its stage and its state.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{
    Cx, El, Env, Mods, PhysicalInput, RenderTier, RendererKind, Runtime, ScrollSpec, Tx,
    WheelEvent, col, el,
};
use rune_kit_extended_scene::chart::Chart3;
use rune_kit_extended_scene::flat::{Camera2, Scene2};
use rune_kit_extended_scene::solid::Scene3;
use rune_kit_extended_scene::{
    SceneEvent, SceneMessages, SceneState2, SceneState3, SceneView2, SceneView3, Stage,
};

use rune::compose::EffectRegistry;
use rune_kit::Kit;

use crate::support::settle;

/// The key of every scene in these tests.
pub const KEY: &str = "hall";

pub struct Host {
    pub stage: Stage,
    /// Keeps what the stage was installed in.
    #[allow(dead_code, reason = "it is kept, never read")]
    pub painters: EffectRegistry,
    pub flat: Scene2,
    pub flat_state: SceneState2,
    pub flat_events: Vec<SceneEvent<2>>,
    pub solid: Scene3,
    pub solid_state: SceneState3,
    pub solid_events: Vec<SceneEvent<3>>,
    pub chart: Option<Chart3>,
    /// Whether the host takes over what the user moved.
    pub accepts: bool,
    pub dark: bool,
    pub german: bool,
    pub tools: bool,
}

impl Host {
    pub fn new() -> Self {
        let stage = Stage::new();
        let mut painters = EffectRegistry::new();
        stage.install(&mut painters);
        Self {
            stage,
            painters,
            flat: Scene2::default(),
            flat_state: SceneState2::new(KEY),
            flat_events: Vec::new(),
            solid: Scene3::default(),
            solid_state: SceneState3::new(KEY),
            solid_events: Vec::new(),
            chart: None,
            accepts: false,
            dark: false,
            german: false,
            tools: false,
        }
    }

    pub fn flat(scene: Scene2) -> Self {
        let mut host = Self::new();
        host.flat = scene;
        host.flat_state.set_camera(Some(Camera2 {
            center: [0.0, 0.0],
            zoom: 20.0,
        }));
        host
    }

    pub fn solid(scene: Scene3) -> Self {
        let mut host = Self::new();
        host.solid = scene;
        host
    }

    pub fn chart(chart: Chart3) -> Self {
        let mut host = Self::new();
        host.chart = Some(chart);
        host
    }

    fn kit(&self) -> Kit {
        let kit = Kit::neutral(self.dark);
        if self.german {
            kit.with_ext(SceneMessages::german())
        } else {
            kit
        }
    }

    pub fn messages(&self) -> SceneMessages {
        self.kit().ext::<SceneMessages>().into_owned()
    }
}

fn take2(host: &mut Host, event: SceneEvent<2>, _: &mut Tx) {
    if let SceneEvent::Moved { id, to, .. } = &event
        && host.accepts
    {
        host.flat.change(id, |object| object.at = *to).unwrap();
    }
    host.flat_events.push(event);
}

fn take3(host: &mut Host, event: SceneEvent<3>, _: &mut Tx) {
    if let SceneEvent::Moved { id, to, .. } = &event
        && host.accepts
    {
        host.solid.change(id, |object| object.at = *to).unwrap();
    }
    host.solid_events.push(event);
}

fn scene2(host: &Host, cx: &mut Cx<Host>) -> El {
    SceneView2::new(
        "Hall",
        &host.stage,
        |h: &Host| &h.flat,
        |h| &h.flat_state,
        |h| &mut h.flat_state,
    )
    .on_event(take2)
    .build(host, cx, &host.kit())
}

fn scene3(host: &Host, cx: &mut Cx<Host>) -> El {
    let view = if host.chart.is_some() {
        SceneView3::chart(
            "Hall",
            &host.stage,
            |h: &Host| h.chart.as_ref().unwrap(),
            |h| &h.solid_state,
            |h| &mut h.solid_state,
        )
    } else {
        SceneView3::new(
            "Hall",
            &host.stage,
            |h: &Host| &h.solid,
            |h| &h.solid_state,
            |h| &mut h.solid_state,
        )
    };
    let view = view
        .on_event(take3)
        .format_length(|length| format!("{length:.2} ells"));
    let view = if host.tools { view.tools() } else { view };
    view.build(host, cx, &host.kit())
}

pub fn view2(host: &Host, cx: &mut Cx<Host>) -> El {
    col().w_full().h_full().child(scene2(host, cx))
}

pub fn view3(host: &Host, cx: &mut Cx<Host>) -> El {
    col().w_full().h_full().child(scene3(host, cx))
}

/// The scene stands in a page that is longer than the window.
pub fn page2(host: &Host, cx: &mut Cx<Host>) -> El {
    col()
        .key("page")
        .w_full()
        .h_full()
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(el().w_full().h(400.0).child(scene2(host, cx)))
        .child(el().key("below").w_full().h(2000.0))
}

/// Opens a window that Rune draws on a graphics card.
pub fn open(host: Host, view: fn(&Host, &mut Cx<Host>) -> El, size: (f32, f32)) -> Runtime<Host> {
    let dark = host.dark;
    let mut rt = Runtime::new(host, view, size, Env::new(dark, 1.0));
    rt.set_renderer_kind(RendererKind::Gpu);
    rt.set_render_tier(Some(RenderTier::HardwareGpu));
    settle(&mut rt);
    rt
}

/// The same window where Rune draws without a graphics card.
pub fn open_without_gpu(
    host: Host,
    view: fn(&Host, &mut Cx<Host>) -> El,
    size: (f32, f32),
) -> Runtime<Host> {
    let dark = host.dark;
    let mut rt = Runtime::new(host, view, size, Env::new(dark, 1.0));
    rt.set_renderer_kind(RendererKind::Cpu);
    rt.set_render_tier(Some(RenderTier::SoftwareCpu));
    settle(&mut rt);
    rt
}

pub fn id(name: &str) -> Id {
    Id::new(name)
}

pub fn canvas() -> String {
    format!("{KEY}/canvas")
}

pub fn list() -> String {
    format!("{KEY}/list")
}

/// A point of the scene's picture as a point of the window.
pub fn in_window<A: 'static>(rt: &Runtime<A>, key: &str, [x, y]: [f32; 2]) -> (f32, f32) {
    let rect = crate::support::rect(rt, key);
    (rect[0] + x, rect[1] + y)
}

pub fn size_of<A: 'static>(rt: &Runtime<A>, key: &str) -> [f32; 2] {
    let rect = crate::support::rect(rt, key);
    [rect[2], rect[3]]
}

/// Where a place of the plan shows in the window.
pub fn spot2(rt: &Runtime<Host>, place: [f32; 2]) -> (f32, f32) {
    let camera = rt.state.flat_state.camera().expect("a camera");
    let size = size_of(rt, &canvas());
    in_window(rt, &canvas(), camera.to_view(place, size))
}

/// Where a place of the hall shows in the window.
pub fn spot3(rt: &Runtime<Host>, place: [f32; 3]) -> (f32, f32) {
    let size = size_of(rt, &canvas());
    let point = rt.state.solid_state.camera().to_view(place, size);
    in_window(rt, &canvas(), point.expect("before the camera"))
}

pub fn press_at<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    settle(rt);
}

pub fn shift<A: 'static>(rt: &mut Runtime<A>, held: bool) {
    rt.physical_input(PhysicalInput::Modifiers(Mods {
        shift: held,
        ..Mods::default()
    }));
    rt.frame(1.0 / 60.0);
}

/// Presses the button, goes to the other place in ten steps and lets go.
pub fn drag<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), to: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(from.0, from.1);
    rt.frame(1.0 / 60.0);
    for step in 1..=10_u8 {
        let part = f32::from(step) / 10.0;
        rt.pointer_move(
            from.0 + (to.0 - from.0) * part,
            from.1 + (to.1 - from.1) * part,
        );
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(to.0, to.1);
    settle(rt);
}

pub fn wheel<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32), dy: f32, mods: Mods) {
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    rt.wheel_event(WheelEvent::new(0.0, dy).at(x, y).mods(mods));
    settle(rt);
}

/// All texts below the element with this key, with their rectangles.
pub fn texts_in<A: 'static>(rt: &Runtime<A>, key: &str) -> Vec<(String, [f32; 4])> {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    let Some(root) = found else { return Vec::new() };
    let inside = format!("{}/", root.path);
    all.iter()
        .filter(|e| !e.exiting && (e.path == root.path || e.path.starts_with(&inside)))
        .filter_map(|e| e.text.clone().map(|text| (text, e.rect)))
        .collect()
}

/// All texts of the window, with their rectangles.
pub fn texts<A: 'static>(rt: &Runtime<A>) -> Vec<(String, [f32; 4])> {
    let all = rt.elements().into_iter().filter(|e| !e.exiting);
    all.filter_map(|e| e.text.clone().map(|text| (text, e.rect)))
        .collect()
}

pub fn shows<A: 'static>(rt: &Runtime<A>, words: &str) -> bool {
    texts(rt).iter().any(|(text, _)| text.contains(words))
}

/// Presses Tab until the focus is on the element with this key or inside it.
pub fn focus<A: 'static>(rt: &mut Runtime<A>, key: &str) {
    for _ in 0..60 {
        if focus_is_in(rt, key) {
            return;
        }
        crate::support::press(rt, rune_kit_extended::rune::Key::Tab);
    }
    panic!("Tab does not reach {key}");
}

pub fn focus_is_in<A: 'static>(rt: &Runtime<A>, key: &str) -> bool {
    let all = rt.elements();
    let root = all.iter().find(|e| e.key.as_deref() == Some(key));
    let root = root.unwrap_or_else(|| panic!("{key} is not there"));
    let inside = format!("{}/", root.path);
    all.iter()
        .any(|e| e.focused && (e.path == root.path || e.path.starts_with(&inside)))
}

pub fn chosen2(rt: &Runtime<Host>) -> Vec<String> {
    let all = rt.state.flat_state.selection().iter();
    all.map(|id| id.as_str().to_owned()).collect()
}

pub fn chosen3(rt: &Runtime<Host>) -> Vec<String> {
    let all = rt.state.solid_state.selection().iter();
    all.map(|id| id.as_str().to_owned()).collect()
}

/// The next number above this one.
pub fn above(number: f32) -> f32 {
    number.next_up()
}
