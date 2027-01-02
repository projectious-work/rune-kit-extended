//! A cave by torchlight: a map of tiles, light with shadows, fire and splinters as particles, ways
//! that are found, ghosts that follow, a gamepad, and sounds that come from their place.

use std::sync::Arc;
use std::time::Duration;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{
    Cx, Drag, El, Key, KeyEvent, Phase, TextStyle, Tx, col, el, row, text,
};
use rune_kit_extended::rune_kit::{Button, Kit};
use rune_kit_extended::view::tokens::Design;
#[cfg(not(target_os = "linux"))]
use rune_kit_extended_devices::Gamepads;
use rune_kit_extended_scene::flat::{
    Camera2, Figure, Object2, Picture, Scene2, Spark, Sparks, Tiles,
};
use rune_kit_extended_scene::{SceneError, SceneState2, SceneView2, Stage};
use rune_kit_extended_sim::game::{
    ActionEvent, Clip, Controls, DeadZone, Input, InputMap, PadButton, PadEvent, Repeat, Stick,
};
use rune_kit_extended_sim::{Settings, SimError, Simulation};

use super::App;

#[path = "cave_look.rs"]
mod look;
#[path = "cave_rules.rs"]
mod rules;
#[cfg(target_os = "linux")]
#[path = "cave_silent.rs"]
mod sound;
#[cfg(not(target_os = "linux"))]
#[path = "cave_sound.rs"]
mod sound;

use look::{CRYSTAL, Fire, GHOST, PLAYER, SIDE, part, sheet};
use rules::{Cave, Command, Rules, SIZE};
#[cfg(target_os = "linux")]
use sound::Gamepads;
pub use sound::Sounds;

/// Why nothing is heard, for people.
const SILENT: &str = if cfg!(target_os = "linux") {
    "This example has no sound on Linux."
} else {
    "No speaker was found."
};

const STEP: Duration = Duration::from_nanos(16_666_667);

/// What a player can do with keys and the cross of a gamepad.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Action {
    Left,
    Right,
    Up,
    Down,
}

/// The page: the run, what the player holds, the sounds, and the scene.
pub struct Underground {
    cave: Arc<Cave>,
    run: Simulation<Rules>,
    controls: Controls<Action>,
    /// `None` before the page showed for the first time.
    pads: Option<Option<Gamepads>>,
    stick: [i8; 2],
    sheet: Arc<Picture>,
    map: Arc<Tiles>,
    walking: Clip,
    fire: Fire,
    left: usize,
    sounds: Option<Sounds>,
    /// Why there is no sound, for people.
    silent: Option<&'static str>,
    mirrored: bool,
    pub scene: Scene2,
    pub state: SceneState2,
    clock: Option<f64>,
}

fn controls() -> Result<Controls<Action>, SimError> {
    let mut map = InputMap::default();
    for (key, button, action) in [
        ("Left", PadButton::Left, Action::Left),
        ("Right", PadButton::Right, Action::Right),
        ("Up", PadButton::Up, Action::Up),
        ("Down", PadButton::Down, Action::Down),
    ] {
        map.bind(Input::key(key), action)?;
        map.bind(Input::Pad(button), action)?;
    }
    for (key, action) in [
        ("a", Action::Left),
        ("d", Action::Right),
        ("w", Action::Up),
        ("s", Action::Down),
    ] {
        map.bind(Input::key(key), action)?;
    }
    Ok(Controls::new(map))
}

fn input(event: &KeyEvent) -> Option<Input> {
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

impl Underground {
    pub fn new() -> Result<Underground, Failure> {
        let cave = Arc::new(Cave::new()?);
        let sheet = Arc::new(sheet()?);
        let cells = cave.layer.raw().to_vec();
        let map = Tiles::new(Arc::clone(&sheet), [SIDE; 2], SIZE, cells, [1.0; 2])?;
        let opaque = |raw| {
            let tile = rune_kit_extended_sim::tiles::Tile::from_raw(raw);
            tile.is_some_and(|tile| cave.tiles.kind(tile).opaque)
        };
        let map = Arc::new(map.opaque(opaque));
        let rules = Rules::new(Arc::clone(&cave));
        let mut own = Underground {
            run: Simulation::new(rules, Settings::new(STEP)?.seed(1)),
            controls: controls()?,
            pads: None,
            stick: [0; 2],
            sheet,
            map,
            walking: Clip::new(
                [PLAYER, PLAYER + 1],
                Duration::from_millis(150),
                Repeat::Loop,
            )?,
            fire: Fire::new(cave.torches.len() + 1)?,
            left: cave.crystals.len(),
            sounds: None,
            silent: None,
            mirrored: false,
            scene: Scene2::default(),
            state: SceneState2::new("cave"),
            clock: None,
            cave,
        };
        own.run.clock_mut().run();
        own.draw()?;
        Ok(own)
    }

    fn start(&mut self, run: Simulation<Rules>) {
        self.run = run;
        self.run.clock_mut().run();
        self.left = self.cave.crystals.len();
        if let Some(sounds) = &mut self.sounds {
            sounds.restart();
        }
    }

    fn restart(&mut self) {
        if let Ok(settings) = Settings::new(STEP) {
            let rules = Rules::new(Arc::clone(&self.cave));
            self.start(Simulation::new(rules, settings.seed(1)));
        }
    }

    /// Plays the run so far once more, from its commands alone.
    fn repeat(&mut self) {
        let recording = self.run.recording().clone();
        if let Ok(run) = Simulation::replay(Rules::new(Arc::clone(&self.cave)), recording) {
            self.start(run);
        }
    }

    /// Turns the sound on or off. On only while a click is handled, as browsers want it.
    fn switch_sound(&mut self) {
        self.silent = None;
        if self.sounds.take().is_none() {
            match Sounds::open(self.run.latest().tick) {
                Ok(sounds) => self.sounds = Some(sounds),
                Err(_) => self.silent = Some(SILENT),
            }
        }
    }

    /// Walks to a place of the cave.
    pub fn go(&mut self, to: [f32; 2]) {
        // A replay takes no commands.
        let _ = self.run.send(Command::Go(to));
    }

    fn tell(&mut self, event: Option<ActionEvent<Action>>) {
        if event.is_some() {
            let holds = |action| i8::from(self.controls.is_held(&action)) * 127;
            let way = [
                holds(Action::Right) - holds(Action::Left),
                holds(Action::Down) - holds(Action::Up),
            ];
            // A replay takes no commands.
            let _ = self.run.send(Command::Walk(way));
        }
    }

    fn read_pads(&mut self) {
        let pads = self.pads.get_or_insert_with(|| Gamepads::open().ok());
        let events = pads.as_mut().map(Gamepads::read).unwrap_or_default();
        for event in events {
            match event {
                PadEvent::Pressed(_, button) => {
                    let event = self.controls.press(Input::Pad(button));
                    self.tell(event);
                }
                PadEvent::Released(_, button) => {
                    let event = self.controls.release(&Input::Pad(button));
                    self.tell(event);
                }
                PadEvent::Moved(_, Stick::Left, push) => {
                    let [x, y] = DeadZone::default().apply(push);
                    let way = [x, -y].map(|n| (n * 127.0) as i8);
                    if way != self.stick {
                        self.stick = way;
                        let _ = self.run.send(Command::Walk(way));
                    }
                }
                PadEvent::Gone(_) => self.release(),
                _ => {}
            }
        }
    }

    fn release(&mut self) {
        let stick = std::mem::take(&mut self.stick);
        if !self.controls.release_all().is_empty() || stick != [0; 2] {
            let _ = self.run.send(Command::Walk([0; 2]));
        }
    }

    pub fn frame(&mut self, clock: f64) -> bool {
        let passed = self.clock.map_or(0.0, |was| (clock - was).clamp(0.0, 0.25));
        self.clock = Some(clock);
        self.read_pads();
        self.run.advance(Duration::from_secs_f64(passed));
        let drawn = self.draw();
        debug_assert!(drawn.is_ok(), "{drawn:?}");
        if let Some(sounds) = &mut self.sounds {
            sounds.follow(&self.cave, &self.run.latest().state);
        }
        true
    }

    /// What someone at the place of the player hears now, for the tests.
    #[cfg(not(target_os = "linux"))]
    #[allow(dead_code)]
    pub fn listen(&self, sounds: &mut Sounds, samples: usize) -> Vec<[f32; 2]> {
        sounds.follow(&self.cave, &self.run.latest().state);
        sounds.render(samples)
    }

    /// Nobody looks: time stands still, all keys count as released, and nothing hums.
    pub fn rest(&mut self) {
        if self.clock.take().is_some() {
            self.release();
            if let Some(sounds) = &mut self.sounds {
                sounds.rest();
            }
        }
    }

    fn sprite(&self, picture: u32, size: f32, mirrored: bool) -> Figure {
        Figure::Sprite {
            picture: Arc::clone(&self.sheet),
            part: part(picture),
            width: size,
            height: size,
            mirrored,
        }
    }

    fn draw(&mut self) -> Result<(), SceneError> {
        let (before, now) = (self.run.previous(), self.run.latest());
        let blend = self.run.clock().blend() as f32;
        let between = |from: [f32; 2], to: [f32; 2]| {
            // Whoever was caught does not slide through the walls.
            let near = (from[0] - to[0]).abs() + (from[1] - to[1]).abs() < 1.0;
            let part = if near { blend } else { 1.0 };
            [0, 1].map(|i: usize| from[i] + (to[i] - from[i]) * part)
        };
        let (old, moment) = (&before.state, &now.state);
        let player = between(old.player, moment.player);
        let [dx, _] = [0, 1].map(|i: usize| moment.player[i] - old.player[i]);
        if dx != 0.0 {
            self.mirrored = dx < 0.0;
        }
        let time = now.time.elapsed();
        let torch = [
            player[0] + if self.mirrored { -0.35 } else { 0.35 },
            player[1],
        ];
        let mut torches = self.cave.torches.clone();
        torches.push(torch);
        self.fire.burn(&torches, time);
        if moment.left.len() < self.left {
            self.fire.shatter(moment.player);
        }
        self.left = moment.left.len();

        let id = Id::new;
        let map = Object2::new(id("map"), "Cave", Figure::Tiles(Arc::clone(&self.map)));
        let mut objects = vec![map.scenery().casting()];
        let way = moment.way.iter().map(|at| Spark {
            at: *at,
            size: 0.22,
            turn: 0.0,
            color: [1.0, 0.95, 0.8, 0.7],
        });
        let way = Figure::Sparks(Arc::new(Sparks::new(way.collect())?));
        objects.push(Object2::new(id("way"), "Way", way).scenery().glowing());
        for own in &moment.left {
            let Some(at) = self.cave.crystals.get(*own) else {
                continue;
            };
            let name = format!("Crystal {}", own + 1);
            let crystal = self.sprite(CRYSTAL, 0.8, false);
            objects.push(
                Object2::new(Id::new(format!("crystal-{own}")), name, crystal)
                    .at(*at)
                    .glowing(),
            );
        }
        let ghosts = old.ghosts.iter().zip(&moment.ghosts).enumerate();
        for (own, ((from, _), (to, awake))) in ghosts {
            let at = between(*from, *to);
            let ghost = self.sprite(GHOST, 1.0, to[0] < from[0]);
            let state = if *awake { "follows" } else { "sleeps" };
            objects.push(
                Object2::new(
                    Id::new(format!("ghost-{own}")),
                    format!("Ghost {}", own + 1),
                    ghost,
                )
                .at(at)
                .state(state),
            );
        }
        let picture = if moment.walks {
            self.walking.picture(time)
        } else {
            PLAYER
        };
        let figure = self.sprite(picture, 1.0, self.mirrored);
        objects.push(Object2::new(id("player"), "Player", figure).at(player));
        let sparks = Figure::Sparks(Arc::new(self.fire.sparks()?));
        objects.push(Object2::new(id("fire"), "Fire", sparks).scenery());
        let lighting = look::lighting(&self.cave, moment, torch, time.as_secs_f32())?;
        self.scene.set(objects)?;
        self.scene.set_lighting(Some(lighting));
        // The camera follows, but not beyond the ends of the cave.
        let [wide, high] = self.state.size().unwrap_or([800.0, 500.0]);
        let zoom = (high / 11.0)
            .max(wide / SIZE[0] as f32)
            .max(high / SIZE[1] as f32);
        let center = [(0, wide), (1, high)].map(|(axis, size): (usize, f32)| {
            let end = SIZE[axis] as f32;
            let half = (size / zoom / 2.0).min(end / 2.0);
            player[axis].clamp(half, end - half)
        });
        self.state.set_camera(Some(Camera2 { center, zoom }));
        Ok(())
    }

    /// The words over the scene.
    pub fn score(&self) -> String {
        let now = self.run.latest();
        let all = self.cave.crystals.len();
        let found = all - now.state.left.len();
        let mode = if self.run.is_replay() {
            "Replay · "
        } else {
            ""
        };
        let caught = match now.state.caught {
            0 => String::new(),
            1 => " · caught once".into(),
            n => format!(" · caught {n} times"),
        };
        let done = if found == all { " · all found!" } else { "" };
        format!("{mode}{found} of {all} crystals{caught}{done}")
    }
}

/// Lets the player walk to where someone presses or drags.
fn floor() -> El {
    el().absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .key("cave/floor")
        .a11y_hidden()
        .on_drag(|app: &mut App, drag: &mut Drag, tx: &mut Tx| {
            let own = &mut app.cave;
            if drag.phase == Phase::Down {
                tx.focus("cave/canvas", false);
            }
            let (Some(camera), Some(size)) = (own.state.camera(), own.state.size()) else {
                return;
            };
            if drag.phase != Phase::Up {
                let to = camera.to_scene([drag.x, drag.y], size);
                own.go(to);
            }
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
        .child(text(app.cave.score()).font(words).color(kit.c.text_base));
    let scene = SceneView2::new(
        "Cave: collect the crystals",
        stage,
        |a: &App| &a.cave.scene,
        |a| &a.cave.state,
        |a| &mut a.cave.state,
    )
    .hud(floor())
    .hud(score)
    .without_toolbar()
    .build(app, cx, kit);
    let button = |name: &str, key: &str, press: fn(&mut Underground)| {
        Button::new(name.to_owned())
            .on_press(move |a: &mut App| press(&mut a.cave))
            .build(kit)
            .key(key.to_owned())
    };
    let sound = if app.cave.sounds.is_some() {
        "Sound off"
    } else {
        "Sound on"
    };
    let silent = app.cave.silent.map(|why| {
        let why = text(why).font(words).color(kit.c.text_muted);
        why.role("status")
    });
    let controls = row()
        .flex_wrap()
        .gap(space.related)
        .items_center()
        .child(button("New round", "cave/new", Underground::restart))
        .child(button("Replay", "cave/replay", Underground::repeat))
        .child(button(sound, "cave/sound", Underground::switch_sound))
        .children(silent);
    let hint = text(
        "Press a place to walk there, or use the arrow keys, WASD or a gamepad. \
         With sound on you hear where the crystals are.",
    );
    // The keys belong to the cave while the scene has the focus.
    let scene = col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .on_key_preview(|a: &mut App, event, _| {
            let Some(input) = input(event) else {
                return false;
            };
            if a.cave.controls.map().action(&input).is_none() {
                return false;
            }
            let event = a.cave.controls.press(input);
            a.cave.tell(event);
            true
        })
        .on_key_up(|a: &mut App, event, _| {
            let ended = input(event).and_then(|input| a.cave.controls.release(&input));
            let mine = ended.is_some();
            a.cave.tell(ended);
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
