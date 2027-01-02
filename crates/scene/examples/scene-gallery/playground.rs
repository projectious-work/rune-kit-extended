//! The core of the engine as a game: a scene tree, a figure, a car, joints, and time that goes back.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, Drag, El, KeyEvent, Phase, Tx, col, el, row, text};
use rune_kit_extended::rune_kit::{Button, Kit};
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended_scene::solid::{Camera3, Mesh, Object3, Scene3};
use rune_kit_extended_scene::{SceneError, SceneState3, SceneView3, Stage, Tone};
use rune_kit_extended_sim::game::{ActionEvent, Controls, Input, InputMap};
use rune_kit_extended_sim::tree::{Matrix3, NodeId};
use rune_kit_extended_sim::{Moments, Settings, SimError, Simulation};

#[path = "playyard.rs"]
mod yard;

use super::App;
use yard::{Command, HILLS, Kind, Look, Paint, STEP, WIDE, Yard, height};

/// Half a second between two kept moments, and two minutes of them.
const EVERY: u64 = 30;
const KEPT: usize = 240;
/// How much faster time goes back than it went.
const BACK: f64 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Action {
    Left,
    Right,
    Ahead,
    Back,
    /// Jumps on foot and brakes in the car.
    Space,
    Switch,
    Rewind,
}

/// A part that is drawn.
struct Part {
    node: NodeId,
    object: Object3,
}

pub struct Playground {
    run: Simulation<Yard>,
    moments: Moments<Yard>,
    controls: Controls<Action>,
    parts: Vec<Part>,
    followed: [NodeId; 2],
    pub scene: Scene3,
    pub state: SceneState3,
    clock: Option<f64>,
    /// The steps still to go back, or nothing if time goes on.
    back: Option<f64>,
    /// The way told last.
    told: [f32; 2],
}

type Failure = Box<dyn std::error::Error>;

fn controls() -> Result<Controls<Action>, SimError> {
    let mut map = InputMap::default();
    for (action, keys, button) in [
        (Action::Left, ["Left", "a"], 0),
        (Action::Ahead, ["Up", "w"], 1),
        (Action::Back, ["Down", "s"], 2),
        (Action::Right, ["Right", "d"], 3),
        (Action::Space, [" ", "j"], 4),
        (Action::Switch, ["e", "f"], 5),
        (Action::Rewind, ["r", "z"], 6),
    ] {
        for key in keys {
            map.bind(Input::key(key), action)?;
        }
        map.bind(Input::Button(button), action)?;
    }
    Ok(Controls::new(map))
}

fn hills() -> Result<Mesh, SceneError> {
    let side = u32::from(HILLS);
    let part = |n: u32| n as f32 / (side - 1) as f32 * 2.0 - 1.0;
    let points = (0..side * side).map(|n| {
        let (x, z) = (part(n % side), part(n / side));
        [x * WIDE / 2.0, height(x, z), z * WIDE / 2.0]
    });
    let faces = (0..side * side).filter(|n| n % side + 1 < side && n / side + 1 < side);
    let faces = faces.flat_map(|n| {
        let (right, front) = (n + 1, n + side);
        [[n, front, right], [right, front, front + 1]]
    });
    Mesh::new(points.collect(), None, None, faces.collect())
}

fn tone(paint: Paint) -> Tone {
    match paint {
        Paint::Ground => Tone::Quiet,
        Paint::Hill => Tone::Good,
        Paint::Wood => Tone::Fixed([0.74, 0.56, 0.37]),
        Paint::Person => Tone::Accent,
        Paint::Skin => Tone::Fixed([0.92, 0.72, 0.56]),
        Paint::Car => Tone::Fixed([0.74, 0.16, 0.13]),
        Paint::Dark | Paint::Heavy => Tone::Neutral,
        Paint::Brick => Tone::Fixed([0.8, 0.43, 0.22]),
    }
}

/// One object for each part of the tree that has a look, named after the part or what it belongs to.
fn parts(yard: &Yard) -> Result<Vec<Part>, SceneError> {
    let cuboid = Arc::new(Mesh::cuboid([1.0; 3])?);
    let ball = Arc::new(Mesh::ball(0.5)?);
    let drum = Arc::new(Mesh::cylinder(0.5, 1.0)?);
    let hills = Arc::new(hills()?);
    let parts = yard
        .tree
        .walk()
        .enumerate()
        .filter_map(|(at, (node, own))| {
            let Look { kind, size, paint } = own.data?;
            let mesh = match kind {
                Kind::Box => &cuboid,
                Kind::Ball => &ball,
                Kind::Drum => &drum,
                Kind::Hills => &hills,
            };
            let id = Id::new(format!("part-{at}"));
            let object = Object3::new(id, own.name.clone(), Arc::clone(mesh))
                .scale(size)
                .tone(tone(paint))
                .scenery();
            Some(Part { node, object })
        });
    Ok(parts.collect())
}

/// The turn of something that is neither larger nor mirrored.
fn turn_of(Matrix3([x, y, z, _]): &Matrix3) -> [f32; 4] {
    let axes = glam::Mat3::from_cols_array_2d(&[*x, *y, *z]);
    glam::Quat::from_mat3(&axes).normalize().to_array()
}

impl Playground {
    pub fn new() -> Result<Playground, Failure> {
        let yard = Yard::new()?;
        let mut state = SceneState3::new("playground");
        state.set_camera(Camera3 {
            target: [0.0, 1.0, 5.0],
            around: 0.5,
            up: 0.35,
            distance: 11.0,
            ..Camera3::default()
        });
        let mut playground = Playground {
            parts: parts(&yard)?,
            followed: [yard.figure, yard.car],
            run: Simulation::new(yard, Settings::new(STEP)?),
            moments: Moments::new(EVERY, KEPT),
            controls: controls()?,
            scene: Scene3::default(),
            state,
            clock: None,
            back: None,
            told: [0.0; 2],
        };
        playground.run.clock_mut().run();
        playground.moments.note(&playground.run);
        playground.draw()?;
        Ok(playground)
    }

    fn restart(&mut self) {
        if let Ok(new) = Playground::new() {
            *self = new;
        }
    }

    fn held(&self, more: Action, less: Action) -> f32 {
        let held = |action| f32::from(u8::from(self.controls.is_held(&action)));
        held(more) - held(less)
    }

    /// The way that the player holds: seen from the camera on foot, or from the driver.
    fn way(&self) -> [f32; 2] {
        let ahead = self.held(Action::Ahead, Action::Back);
        if self.run.latest().state.drives {
            return [self.held(Action::Left, Action::Right), ahead];
        }
        let side = self.held(Action::Right, Action::Left);
        let (sin, cos) = self.state.camera().around.sin_cos();
        [side * cos - ahead * sin, -side * sin - ahead * cos]
    }

    fn tell(&mut self, event: Option<ActionEvent<Action>>) {
        let drives = self.run.latest().state.drives;
        let command = match event {
            Some(ActionEvent::Started(Action::Rewind)) => {
                self.back = Some(0.0);
                return;
            }
            Some(ActionEvent::Ended(Action::Rewind)) => {
                self.back = None;
                // The model is at an earlier moment and knows only the keys of that time.
                self.told = [f32::NAN; 2];
                Command::Brake(drives && self.controls.is_held(&Action::Space))
            }
            Some(ActionEvent::Started(Action::Switch)) => Command::Switch,
            Some(ActionEvent::Started(Action::Space)) if !drives => Command::Jump,
            Some(ActionEvent::Started(Action::Space)) => Command::Brake(true),
            Some(ActionEvent::Ended(Action::Space)) => Command::Brake(false),
            _ => return,
        };
        // Nothing is refused: this run is no replay.
        let _ = self.run.send(command);
    }

    /// Presses or releases one of the buttons above the scene.
    pub fn hold(&mut self, button: u16, down: bool) {
        let input = Input::Button(button);
        let event = if down {
            self.controls.press(input)
        } else {
            self.controls.release(&input)
        };
        self.tell(event);
    }

    pub fn frame(&mut self, clock: f64) -> bool {
        let passed = self.clock.map_or(0.0, |was| (clock - was).clamp(0.0, 0.1));
        self.clock = Some(clock);
        if let Some(back) = self.back {
            let steps = back + passed / STEP.as_secs_f64() * BACK;
            self.back = Some(steps.fract());
            let now = self.run.latest().tick;
            let first = self.moments.earliest().unwrap_or(now);
            let to = now.saturating_sub(steps as u64).max(first);
            let went = self.moments.go_to(&mut self.run, to);
            debug_assert!(went.is_ok(), "{went:?}");
        } else {
            let way = self.way();
            if way != self.told {
                let _ = self.run.send(Command::Go(way));
                self.told = way;
            }
            let drove = self.run.latest().state.drives;
            self.run.advance(Duration::from_secs_f64(passed));
            self.moments.note(&self.run);
            if drove != self.run.latest().state.drives {
                // Who got in or out stands still until told again.
                self.told = [f32::NAN; 2];
            }
        }
        let drawn = self.draw();
        debug_assert!(drawn.is_ok(), "{drawn:?}");
        self.look(passed as f32);
        true
    }

    /// Nobody looks: time stands still and all keys count as released.
    pub fn rest(&mut self) {
        if self.clock.take().is_some() && !self.controls.release_all().is_empty() {
            self.back = None;
            let _ = self.run.send(Command::Brake(false));
        }
    }

    fn draw(&mut self) -> Result<(), SceneError> {
        let (before, now) = (&self.run.previous().state, &self.run.latest().state);
        let frame = before.frame.blend(&now.frame, self.run.clock().blend());
        let places = frame.ids().iter().zip(frame.matrices().iter());
        let places: BTreeMap<&NodeId, &Matrix3> = places.collect();
        let objects = self.parts.iter().filter_map(|part| {
            let matrix = places.get(&part.node)?;
            let object = part.object.clone().at(matrix.origin());
            Some(object.turn(turn_of(matrix)))
        });
        self.scene.set(objects.collect())
    }

    /// Moves the camera after the figure or the car. In the car it turns with it.
    fn look(&mut self, passed: f32) {
        let state = &self.run.latest().state;
        let node = self.followed[usize::from(state.drives)];
        let at = state.frame.position(node);
        let Some(Matrix3([_, _, [x, _, z], at])) = at.and_then(|at| state.frame.matrices().get(at))
        else {
            return;
        };
        let mut camera = self.state.camera();
        let soon = 1.0 - (-passed * 8.0).exp();
        let goal = [at[0], at[1] + 0.6, at[2]];
        camera.target = std::array::from_fn(|i| {
            let was = camera.target[i];
            was + (goal[i] - was) * soon
        });
        if state.drives && state.speed > 1.0 {
            let behind = f32::atan2(-x, -z);
            let turn = (behind - camera.around)
                .sin()
                .atan2((behind - camera.around).cos());
            camera.around += turn * (1.0 - (-passed * 2.5).exp());
        }
        self.state.set_camera(camera);
    }

    /// The words over the scene.
    pub fn words(&self) -> String {
        let now = self.run.latest();
        let seconds = now.time.seconds();
        let what = if self.back.is_some() {
            "Going back".to_owned()
        } else if now.state.drives {
            format!("{:.0} km/h", now.state.speed.abs() * 3.6)
        } else if now.state.near {
            "Press E to get into the car".to_owned()
        } else {
            "On foot".to_owned()
        };
        format!("{what} · {seconds:.1} s")
    }
}

/// A button that counts as held while it is pressed.
fn hold(kit: &Kit, name: &str, label: &str, number: u16) -> El {
    Button::new(name.to_owned())
        .build(kit)
        .key(format!("playground/{number}"))
        .label(label.to_owned())
        .min_w(44.0)
        .on_drag(
            move |app: &mut App, drag: &mut Drag, _: &mut Tx| match drag.phase {
                Phase::Down => app.playground.hold(number, true),
                Phase::Up => app.playground.hold(number, false),
                Phase::Move => {}
            },
        )
}

fn pressed(app: &mut App, event: &KeyEvent) -> bool {
    let Some(input) = super::game::input(event) else {
        return false;
    };
    let game = &mut app.playground;
    if game.controls.map().action(&input).is_none() {
        return false;
    }
    let event = game.controls.press(input);
    game.tell(event);
    true
}

fn released(app: &mut App, event: &KeyEvent) -> bool {
    let game = &mut app.playground;
    let ended = super::game::input(event).and_then(|input| game.controls.release(&input));
    let mine = ended.is_some();
    game.tell(ended);
    mine
}

pub fn view(app: &App, cx: &mut Cx<App>, kit: &Kit, stage: &Stage) -> El {
    let space = kit.ext::<Design>().spacing();
    let (game, words) = (&app.playground, kit.ty.ui);
    let drives = game.run.latest().state.drives;
    let score = el()
        .absolute(space.related, space.related)
        .fill(kit.c.layer_01)
        .radius(6.0)
        .px(space.related)
        .py(space.control)
        .child(text(game.words()).font(words).color(kit.c.text_base));
    let scene = SceneView3::new(
        "Playground: walk, drive and turn back time",
        stage,
        |a: &App| &a.playground.scene,
        |a| &a.playground.state,
        |a| &mut a.playground.state,
    )
    .hud(score)
    .without_toolbar()
    .build(app, cx, kit);
    let (ahead, back, space_bar, switch) = if drives {
        ("Drive ahead", "Brake or drive back", "Brake", "Get out")
    } else {
        ("Walk away", "Walk nearer", "Jump", "Get in")
    };
    let controls = row()
        .flex_wrap()
        .gap(space.related)
        .items_center()
        .child(hold(kit, "◀", "Left", 0))
        .child(hold(kit, "▲", ahead, 1))
        .child(hold(kit, "▼", back, 2))
        .child(hold(kit, "▶", "Right", 3))
        .child(hold(kit, space_bar, space_bar, 4))
        .child(hold(kit, switch, switch, 5))
        .child(hold(kit, "Hold to go back in time", "Go back in time", 6))
        .child(
            Button::new("Start again")
                .on_press(|a: &mut App| a.playground.restart())
                .build(kit)
                .key("playground/new"),
        );
    let hint = text(
        "Click the scene. Go with the arrow keys or WASD, jump or brake with the space bar, get into \
         the car with E, and hold R to go back in time. Drag to turn the view.",
    );
    // The keys belong to the game while the scene has the focus.
    let scene = col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .on_key_preview(|a: &mut App, event, _| pressed(a, event))
        .on_key_up(|a: &mut App, event, _| released(a, event))
        .child(scene);
    col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(space.group)
        .child(controls)
        .child(scene)
        .child(hint.font(words).color(kit.c.text_muted).wrap())
}
