//! A small game: steps of the simulation, bodies of the physics, pictures from a sheet, controls
//! that a player holds, and the score over the scene.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{
    Cx, Drag, El, Key, KeyEvent, Phase, TextStyle, Tx, col, el, row, text,
};
use rune_kit_extended::rune_kit::{Button, Kit};
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended_scene::flat::{Camera2, Figure, Object2, Picture, Scene2};
use rune_kit_extended_scene::{SceneError, SceneState2, SceneView2, Stage, Tone};
use rune_kit_extended_sim::game::{
    ActionEvent, Clip, Controls, Input, InputMap, Repeat, SpriteSheet,
};
use rune_kit_extended_sim::physics::d2::{Body, Shape, World};
use rune_kit_extended_sim::{Digest, Model, Settings, SimError, Simulation, Step};

use super::App;

const STEP: Duration = Duration::from_nanos(16_666_667);
const SPEED: f32 = 170.0;
const JUMP: f32 = 430.0;
/// Half of the size of the player.
const HALF: [f32; 2] = [13.0, 18.0];
/// The end of the level.
const LENGTH: f32 = 880.0;
const START: [f32; 2] = [60.0, 260.0];
/// Middle and half size of the ground and of what floats above it.
const GROUND: [([f32; 2], [f32; 2]); 6] = [
    ([240.0, 320.0], [240.0, 20.0]),
    ([720.0, 320.0], [160.0, 20.0]),
    ([240.0, 230.0], [60.0, 8.0]),
    ([400.0, 165.0], [60.0, 8.0]),
    ([560.0, 230.0], [50.0, 8.0]),
    ([740.0, 200.0], [70.0, 8.0]),
];
const STARS: [[f32; 2]; 6] = [
    [150.0, 280.0],
    [240.0, 195.0],
    [400.0, 130.0],
    [560.0, 195.0],
    [740.0, 165.0],
    [840.0, 280.0],
];

/// What a player can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    Left,
    Right,
    Jump,
}

/// What the game hears: the way to walk, or a jump.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Walk(i8),
    Jump,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Thing {
    Player,
    Ground(usize),
    Star(usize),
}

/// The rules.
struct Rules {
    world: World<Thing>,
    walk: i8,
    faces_left: bool,
    left: BTreeSet<usize>,
    falls: u32,
}

/// What the view needs of a moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    player: [f32; 2],
    walks: bool,
    faces_left: bool,
    stars: BTreeSet<usize>,
    falls: u32,
}

impl Rules {
    fn new() -> Result<Rules, SimError> {
        let mut world = World::new([0.0, 1100.0], STEP)?;
        for (at, (middle, half)) in GROUND.into_iter().enumerate() {
            let body = Body::fixed(Shape::Box { half }).at(middle).friction(0.0);
            world.insert(Thing::Ground(at), body)?;
        }
        for (at, middle) in STARS.into_iter().enumerate() {
            let star = Body::fixed(Shape::Ball { radius: 12.0 }).at(middle).zone();
            world.insert(Thing::Star(at), star)?;
        }
        let player = Body::dynamic(Shape::Box { half: HALF });
        let player = player.at(START).upright().friction(0.0);
        world.insert(Thing::Player, player)?;
        Ok(Rules {
            world,
            walk: 0,
            faces_left: false,
            left: (0..STARS.len()).collect(),
            falls: 0,
        })
    }

    fn stands(&self, at: [f32; 2]) -> bool {
        [-0.9, 0.9].into_iter().any(|side| {
            // Below the feet, so that the ray does not meet the player.
            let from = [at[0] + HALF[0] * side, at[1] + HALF[1] + 1.0];
            let hit = self.world.cast_ray(from, [0.0, 1.0], 5.0);
            hit.is_some_and(|hit| matches!(hit.body, Thing::Ground(_)))
        })
    }

    fn player(&self) -> ([f32; 2], [f32; 2]) {
        let place = self.world.placement(&Thing::Player);
        place.map_or((START, [0.0; 2]), |p| (p.at, p.velocity))
    }

    fn turn(&mut self, commands: &[Command]) -> Result<(), SimError> {
        let (at, [_, mut falling]) = self.player();
        for command in commands {
            match command {
                Command::Walk(way) => {
                    self.walk = way.signum();
                    if *way != 0 {
                        self.faces_left = *way < 0;
                    }
                }
                Command::Jump if self.stands(at) => falling = -JUMP,
                Command::Jump => {}
            }
        }
        let velocity = [f32::from(self.walk) * SPEED, falling];
        self.world.set_velocity(&Thing::Player, velocity)?;
        for contact in self.world.step() {
            if let ((Thing::Player, Thing::Star(star)), true) = (contact.bodies, contact.touching)
                && self.left.remove(&star)
            {
                self.world.remove(&Thing::Star(star))?;
            }
        }
        if self.player().0[1] > 600.0 {
            self.falls += 1;
            self.world.move_to(&Thing::Player, START)?;
            self.world.set_velocity(&Thing::Player, [0.0; 2])?;
        }
        Ok(())
    }
}

impl Model for Rules {
    type Command = Command;
    type State = Moment;

    fn step(&mut self, step: &mut Step<'_, Command>) {
        // Every body and number is known, so that nothing can be refused.
        let done = self.turn(step.commands);
        debug_assert!(done.is_ok(), "{done:?}");
    }

    fn state(&self) -> Moment {
        Moment {
            player: self.player().0,
            walks: self.walk != 0,
            faces_left: self.faces_left,
            stars: self.left.clone(),
            falls: self.falls,
        }
    }

    fn digest(&self, digest: &mut Digest) {
        self.world.digest(digest);
        digest.u64(self.left.len() as u64);
    }
}

/// The page: the run, what the player holds, and the scene.
pub struct Game {
    run: Simulation<Rules>,
    controls: Controls<Action>,
    sheet: Arc<Picture>,
    cells: SpriteSheet,
    walking: Clip,
    twinkle: Clip,
    pub scene: Scene2,
    pub state: SceneState2,
    clock: Option<f64>,
}

const SIDE: u32 = 16;
/// Pictures of the sheet: four of the player, two of a star.
const PICTURES: u32 = 6;

/// Draws the sheet, so that the example needs no file.
fn sheet() -> Result<Picture, SceneError> {
    const LEGS: [[u32; 2]; 4] = [[5, 9], [4, 10], [5, 9], [6, 8]];
    let color = |picture: u32, x: u32, y: u32| -> [u8; 4] {
        let (skin, coat, dark) = ([244, 200, 160], [58, 110, 220], [40, 44, 60]);
        let opaque = |[r, g, b]: [u8; 3]| [r, g, b, 255];
        if let Some(legs) = LEGS.get(picture as usize) {
            return match (x, y) {
                (5..=10, 1) | (4..=11, 2) => opaque(dark),
                (9, 4) => opaque(dark),
                (5..=10, 3..=6) => opaque(skin),
                (4..=11, 7..=11) => opaque(coat),
                (_, 12..=15) if legs.iter().any(|leg| (*leg..leg + 2).contains(&x)) => opaque(dark),
                _ => [0; 4],
            };
        }
        let far = x.abs_diff(7).min(x.abs_diff(8)) + y.abs_diff(7).min(y.abs_diff(8));
        let size = if picture == 4 { 6 } else { 5 };
        match far {
            0..=2 => [255, 236, 150, 255],
            _ if far <= size => [240, 180, 40, 255],
            _ => [0; 4],
        }
    };
    let pixels = (0..SIDE).flat_map(|y| (0..SIDE * PICTURES).map(move |x| (x, y)));
    let pixels = pixels.flat_map(|(x, y)| color(x / SIDE, x % SIDE, y));
    Picture::new(SIDE * PICTURES, SIDE, pixels.collect())
}

fn controls() -> Result<Controls<Action>, SimError> {
    let mut map = InputMap::default();
    for (key, action) in [
        ("Left", Action::Left),
        ("a", Action::Left),
        ("Right", Action::Right),
        ("d", Action::Right),
        ("Up", Action::Jump),
        ("w", Action::Jump),
        (" ", Action::Jump),
    ] {
        map.bind(Input::key(key), action)?;
    }
    for (button, action) in (0..).zip([Action::Left, Action::Right, Action::Jump]) {
        map.bind(Input::Button(button), action)?;
    }
    Ok(Controls::new(map))
}

pub(super) fn input(event: &KeyEvent) -> Option<Input> {
    let mods = event.mods;
    if mods.cmd || mods.ctrl || mods.alt {
        return None;
    }
    Some(match &event.key {
        Key::Left => Input::key("Left"),
        Key::Right => Input::key("Right"),
        Key::Up => Input::key("Up"),
        Key::Down => Input::key("Down"),
        Key::Text(t) => Input::key(t.to_lowercase()),
        _ => return None,
    })
}

type Failure = Box<dyn std::error::Error>;

impl Game {
    pub fn new() -> Result<Game, Failure> {
        let each = Duration::from_millis(110);
        let mut game = Game {
            run: Simulation::new(Rules::new()?, Settings::new(STEP)?.seed(1)),
            controls: controls()?,
            sheet: Arc::new(sheet()?),
            cells: SpriteSheet::new(PICTURES, 1)?,
            walking: Clip::new([1, 0, 3, 0], each, Repeat::Loop)?,
            twinkle: Clip::new([4, 5], each * 4, Repeat::BackAndForth)?,
            scene: Scene2::default(),
            state: SceneState2::new("game"),
            clock: None,
        };
        game.run.clock_mut().run();
        game.draw()?;
        Ok(game)
    }

    fn restart(&mut self) {
        if let (Ok(rules), Ok(settings)) = (Rules::new(), Settings::new(STEP)) {
            self.run = Simulation::new(rules, settings.seed(1));
            self.run.clock_mut().run();
        }
    }

    /// Plays the run so far once more, from its commands alone.
    fn repeat(&mut self) {
        let recording = self.run.recording().clone();
        if let Ok(rules) = Rules::new()
            && let Ok(run) = Simulation::replay(rules, recording)
        {
            self.run = run;
            self.run.clock_mut().run();
        }
    }

    fn tell(&mut self, event: Option<ActionEvent<Action>>) {
        let command = match event {
            Some(ActionEvent::Started(Action::Jump)) => Command::Jump,
            Some(_) => {
                let holds = |action| i8::from(self.controls.is_held(&action));
                Command::Walk(holds(Action::Right) - holds(Action::Left))
            }
            None => return,
        };
        // A replay takes no commands.
        let _ = self.run.send(command);
    }

    pub fn frame(&mut self, clock: f64) -> bool {
        let passed = self.clock.map_or(0.0, |was| (clock - was).clamp(0.0, 0.25));
        self.clock = Some(clock);
        self.run.advance(Duration::from_secs_f64(passed));
        let drawn = self.draw();
        debug_assert!(drawn.is_ok(), "{drawn:?}");
        true
    }

    /// Nobody looks: time stands still and all keys count as released.
    pub fn rest(&mut self) {
        if self.clock.take().is_some() && !self.controls.release_all().is_empty() {
            let _ = self.run.send(Command::Walk(0));
        }
    }

    fn sprite(&self, picture: u32, mirrored: bool) -> Figure {
        let [left, top, right, bottom] = self.cells.region(picture).unwrap_or([0.0, 0.0, 1.0, 1.0]);
        let [wide, high] = self.sheet.size().map(|n| n as f32);
        let pixel = |part: f32, of: f32| (part * of).round() as u32;
        Figure::Sprite {
            picture: Arc::clone(&self.sheet),
            part: [
                pixel(left, wide),
                pixel(top, high),
                pixel(right - left, wide),
                pixel(bottom - top, high),
            ],
            width: 40.0,
            height: 40.0,
            mirrored,
        }
    }

    fn draw(&mut self) -> Result<(), SceneError> {
        let (before, now) = (self.run.previous(), self.run.latest());
        let blend = self.run.clock().blend() as f32;
        let place: [f32; 2] = std::array::from_fn(|i| {
            let (from, to) = (before.state.player[i], now.state.player[i]);
            from + (to - from) * blend
        });
        let time = now.time.elapsed();
        let moment = &now.state;
        let ground = GROUND.into_iter().enumerate().map(|(at, (middle, half))| {
            let shape = Figure::Box {
                width: half[0] * 2.0,
                height: half[1] * 2.0,
                corner: 4.0,
            };
            let object = Object2::new(Id::new(format!("ground-{at}")), "Ground", shape);
            object.at(middle).tone(Tone::Good).scenery()
        });
        let mut objects: Vec<Object2> = ground.collect();
        let star = self.sprite(self.twinkle.picture(time), false);
        objects.extend(moment.stars.iter().filter_map(|at| {
            let name = format!("Star {}", at + 1);
            let object = Object2::new(Id::new(format!("star-{at}")), name, star.clone());
            Some(object.at(*STARS.get(*at)?))
        }));
        let picture = if moment.walks {
            self.walking.picture(time)
        } else {
            0
        };
        let player = self.sprite(picture, moment.faces_left);
        objects.push(
            Object2::new(Id::new("player"), "Player", player)
                .at(place)
                .layer(1),
        );
        self.scene.set(objects)?;
        // The camera follows, but not beyond the ends of the level.
        let [wide, high] = self.state.size().unwrap_or([800.0, 500.0]);
        let zoom = (high / 340.0).min(wide / 420.0);
        let half = (wide / zoom / 2.0).min(LENGTH / 2.0);
        self.state.set_camera(Some(Camera2 {
            center: [
                place[0].clamp(half, LENGTH - half),
                350.0 - high / zoom / 2.0,
            ],
            zoom,
        }));
        Ok(())
    }

    /// The words over the scene.
    fn score(&self) -> String {
        let now = self.run.latest();
        let found = STARS.len() - now.state.stars.len();
        let seconds = now.time.seconds();
        let mode = if self.run.is_replay() {
            "Replay · "
        } else {
            ""
        };
        format!("{mode}{found} of {} stars · {seconds:.0} s", STARS.len())
    }
}

/// A button that counts as held while it is pressed.
fn hold(kit: &Kit, name: &str, label: &str, number: u16) -> El {
    Button::new(name.to_owned())
        .build(kit)
        .key(format!("game/{number}"))
        .label(label.to_owned())
        .min_w(56.0)
        .on_drag(move |app: &mut App, drag: &mut Drag, _: &mut Tx| {
            let input = Input::Button(number);
            let event = match drag.phase {
                Phase::Down => app.game.controls.press(input),
                Phase::Up => app.game.controls.release(&input),
                Phase::Move => None,
            };
            app.game.tell(event);
        })
}

pub fn view(app: &App, cx: &mut Cx<App>, kit: &Kit, stage: &Stage) -> El {
    let space = kit.ext::<Design>().spacing();
    let words: TextStyle = kit.ty.ui;
    let score = el()
        .absolute(space.related, space.related)
        .fill(kit.c.layer_01)
        .radius(6.0)
        .px(space.related)
        .py(space.control)
        .child(text(app.game.score()).font(words).color(kit.c.text_base));
    let scene = SceneView2::new(
        "Game: collect the stars",
        stage,
        |a: &App| &a.game.scene,
        |a| &a.game.state,
        |a| &mut a.game.state,
    )
    .hud(score)
    .without_toolbar()
    .build(app, cx, kit);
    let button = |name: &str, key: &str, press: fn(&mut Game)| {
        Button::new(name.to_owned())
            .on_press(move |a: &mut App| press(&mut a.game))
            .build(kit)
            .key(key.to_owned())
    };
    let controls = row()
        .flex_wrap()
        .gap(space.related)
        .items_center()
        .child(hold(kit, "◀", "Walk left", 0))
        .child(hold(kit, "▶", "Walk right", 1))
        .child(hold(kit, "▲", "Jump", 2))
        .child(button("New game", "game/new", Game::restart))
        .child(button("Replay", "game/replay", Game::repeat));
    let hint =
        text("Click the game. Walk with the arrow keys or A and D, jump with the space bar.");
    // The keys belong to the game while the scene has the focus.
    let scene = col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .on_key_preview(|a: &mut App, event, _| {
            let Some(input) = input(event) else {
                return false;
            };
            if a.game.controls.map().action(&input).is_none() {
                return false;
            }
            let event = a.game.controls.press(input);
            a.game.tell(event);
            true
        })
        .on_key_up(|a: &mut App, event, _| {
            let ended = input(event).and_then(|input| a.game.controls.release(&input));
            let mine = ended.is_some();
            a.game.tell(ended);
            mine
        })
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
