//! Two players push a ball, each on a computer of their own, with a line between them that is as bad as
//! one likes. Both computers and the server are in this window; only messages go between them.

use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, Drag, El, Key, KeyEvent, Phase, Tx, col, row, text};
use rune_kit_extended::rune_kit::{Button, Kit, SegmentedControl};
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended_scene::flat::{Camera2, Figure, Object2, Scene2};
use rune_kit_extended_scene::{SceneError, SceneState2, SceneView2, Stage, Tone};
use rune_kit_extended_sim::physics::d2::{Body, Shape, World};
use rune_kit_extended_sim::together::{Client, PlayerId, Server, ToClient, ToServer, Turn};
use rune_kit_extended_sim::{Digest, Model, Random, SimError, Step};

use super::App;

const STEP: Duration = Duration::from_micros(16_667);
/// Half of the size of the field.
const FIELD: [f32; 2] = [300.0, 180.0];
/// Half of the height of a goal.
const GOAL: f32 = 60.0;
const PLAYER: f32 = 20.0;
const BALL: f32 = 13.0;
const PLAYERS: [PlayerId; 2] = [PlayerId(1), PlayerId(2)];

/// Name of a line, its shortest and longest way in steps, and how many messages it loses.
const LINES: [(&str, (u64, u64), f64); 3] = [
    ("Good", (1, 2), 0.0),
    ("Mobile", (4, 8), 0.05),
    ("Bad", (9, 16), 0.25),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Thing {
    Ball,
    Player(PlayerId),
    Wall(u8),
}

/// Where a player wants to go, each part -1, 0 or 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Go([i8; 2]);

/// The rules. Every computer has a copy of them.
#[derive(Clone)]
struct Rules {
    world: World<Thing>,
    goes: BTreeMap<PlayerId, [i8; 2]>,
    score: [u32; 2],
}

/// What the views need.
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    things: BTreeMap<Thing, [f32; 2]>,
    score: [u32; 2],
}

fn kick_off(player: PlayerId) -> [f32; 2] {
    let side = if player == PLAYERS[0] { -1.0 } else { 1.0 };
    [side * 150.0, 0.0]
}

impl Rules {
    fn new() -> Result<Rules, SimError> {
        let mut world = World::new([0.0; 2], STEP)?;
        let [wide, high] = FIELD;
        let side = (high - GOAL) / 2.0;
        let walls = [
            ([0.0, -high - 20.0], [wide + 80.0, 20.0]),
            ([0.0, high + 20.0], [wide + 80.0, 20.0]),
            ([-wide - 20.0, -high + side], [20.0, side]),
            ([-wide - 20.0, high - side], [20.0, side]),
            ([wide + 20.0, -high + side], [20.0, side]),
            ([wide + 20.0, high - side], [20.0, side]),
        ];
        for (at, (middle, half)) in (0..).zip(walls) {
            let wall = Body::fixed(Shape::Box { half }).at(middle).bounce(0.8);
            world.insert(Thing::Wall(at), wall.friction(0.0))?;
        }
        let ball = Body::dynamic(Shape::Ball { radius: BALL }).bounce(0.8);
        world.insert(
            Thing::Ball,
            ball.friction(0.0).density(0.3).drag(0.5, 0.5).fast(),
        )?;
        Ok(Rules {
            world,
            goes: BTreeMap::new(),
            score: [0; 2],
        })
    }

    fn make(&mut self, turns: &[Turn<Go>]) -> Result<(), SimError> {
        for turn in turns {
            match turn {
                Turn::Joined(player) => {
                    let body = Body::dynamic(Shape::Ball { radius: PLAYER });
                    let body = body.at(kick_off(*player)).friction(0.0).upright();
                    self.world.insert(Thing::Player(*player), body)?;
                    self.goes.insert(*player, [0; 2]);
                }
                Turn::Left(player) => {
                    self.world.remove(&Thing::Player(*player))?;
                    self.goes.remove(player);
                }
                Turn::Does(player, Go(way)) => {
                    self.goes.insert(*player, way.map(i8::signum));
                }
            }
        }
        for (player, way) in &self.goes {
            let thing = Thing::Player(*player);
            let Some(place) = self.world.placement(&thing) else {
                continue;
            };
            let [x, y] = way.map(f32::from);
            let speed = if x != 0.0 && y != 0.0 { 150.0 } else { 210.0 };
            // They need a moment to start and to stop.
            let wanted = [x * speed, y * speed];
            let velocity =
                std::array::from_fn(|i| place.velocity[i] + (wanted[i] - place.velocity[i]) * 0.2);
            self.world.set_velocity(&thing, velocity)?;
        }
        self.world.step();
        let ball = self
            .world
            .placement(&Thing::Ball)
            .map_or([0.0; 2], |p| p.at);
        if ball[0].abs() > FIELD[0] + BALL {
            self.score[usize::from(ball[0] < 0.0)] += 1;
            self.world.move_to(&Thing::Ball, [0.0; 2])?;
            self.world.set_velocity(&Thing::Ball, [0.0; 2])?;
            for player in self.goes.keys() {
                self.world
                    .move_to(&Thing::Player(*player), kick_off(*player))?;
            }
        }
        Ok(())
    }
}

impl Model for Rules {
    type Command = Turn<Go>;
    type State = Moment;

    fn step(&mut self, step: &mut Step<'_, Turn<Go>>) {
        let made = self.make(step.commands);
        debug_assert!(made.is_ok(), "{made:?}");
    }

    fn state(&self) -> Moment {
        let things = self.world.placements();
        Moment {
            things: things.map(|(thing, place)| (*thing, place.at)).collect(),
            score: self.score,
        }
    }

    fn digest(&self, digest: &mut Digest) {
        self.world.digest(digest);
        for score in self.score {
            digest.u64(u64::from(score));
        }
        for way in self.goes.values() {
            digest.bytes(&way.map(|n| n as u8));
        }
    }
}

/// Messages under way in one direction.
struct Line<T> {
    random: Random,
    messages: VecDeque<(u64, T)>,
}

impl<T> Line<T> {
    fn new(seed: u64) -> Line<T> {
        Line {
            random: Random::new(seed),
            messages: VecDeque::new(),
        }
    }

    fn put(&mut self, now: u64, message: T, line: usize) {
        let (_, (short, long), loss) = LINES[line];
        if !self.random.chance(loss) {
            let takes = short + self.random.below(long - short + 1);
            self.messages.push_back((now + takes, message));
        }
    }

    /// Those that arrive now. They may overtake each other.
    fn take(&mut self, now: u64) -> Vec<T> {
        let (there, rest) = std::mem::take(&mut self.messages)
            .into_iter()
            .partition(|(at, _)| *at <= now);
        self.messages = rest;
        let there: VecDeque<(u64, T)> = there;
        there.into_iter().map(|(_, message)| message).collect()
    }
}

/// One of the two computers.
struct Seat {
    client: Client<Rules, Go>,
    up: Line<ToServer<Go>>,
    down: Line<ToClient<Rules, Go>>,
    goes: [i8; 2],
    /// How far things are still drawn from their place after a correction; it fades.
    off: BTreeMap<Thing, [f32; 2]>,
    scene: Scene2,
    state: SceneState2,
}

pub struct Pair {
    server: Server<Rules, Go>,
    seats: [Seat; 2],
    line: usize,
    ticks: u64,
    rest: f64,
    last: Option<f64>,
    /// The keys and buttons that are held: left, right, up, down.
    held: [bool; 4],
}

impl Seat {
    fn new(player: PlayerId, key: &str) -> Seat {
        let seed = u64::from(player.0);
        Seat {
            client: Client::new(player),
            up: Line::new(seed),
            down: Line::new(seed + 10),
            goes: [0; 2],
            off: BTreeMap::new(),
            scene: Scene2::default(),
            state: SceneState2::new(key),
        }
    }

    fn go(&mut self, way: [i8; 2]) {
        if self.goes != way && self.client.send(Go(way)).is_ok() {
            self.goes = way;
        }
    }

    /// What is between the last two steps, and off by what is left of corrections.
    fn place(&self, thing: Thing) -> Option<[f32; 2]> {
        let (before, now) = (self.client.previous()?, self.client.latest()?);
        let to = *now.state.things.get(&thing)?;
        let from = before.state.things.get(&thing).copied().unwrap_or(to);
        let blend = self.client.blend() as f32;
        let off = self.off.get(&thing).copied().unwrap_or_default();
        Some(std::array::from_fn(|i| {
            from[i] + (to[i] - from[i]) * blend + off[i]
        }))
    }

    /// Glides to the corrected places instead of jumping there.
    fn soften(&mut self) {
        for off in self.off.values_mut() {
            *off = off.map(|n| n * 0.85);
        }
        let Some(correction) = self.client.take_correction() else {
            return;
        };
        for (thing, is) in &correction.after.state.things {
            if let Some(was) = correction.before.state.things.get(thing) {
                let off = self.off.entry(*thing).or_default();
                let sum: [f32; 2] = std::array::from_fn(|i| off[i] + was[i] - is[i]);
                // Something was put elsewhere, as after a goal.
                let jumps = sum.iter().any(|n| n.abs() > 80.0);
                *off = if jumps { [0.0; 2] } else { sum };
            }
        }
    }

    /// A simple player: stays behind the ball and pushes it to the other side.
    fn think(&mut self) {
        let Some(now) = self.client.latest() else {
            return;
        };
        let me = now.state.things.get(&Thing::Player(self.client.player()));
        let (Some(me), Some(ball)) = (me, now.state.things.get(&Thing::Ball)) else {
            return;
        };
        let behind = me[0] > ball[0] + 10.0;
        let goal = if behind {
            *ball
        } else {
            let past = if ball[1] > 0.0 { -45.0 } else { 45.0 };
            [ball[0] + 60.0, ball[1] + past]
        };
        let way = |to: f32, from: f32| {
            let far = to - from;
            if far.abs() < 7.0 {
                0
            } else {
                far.signum() as i8
            }
        };
        self.go([way(goal[0], me[0]), way(goal[1], me[1])]);
    }

    fn draw(&mut self) -> Result<(), SceneError> {
        let [wide, high] = FIELD;
        let field = Figure::Box {
            width: wide * 2.0,
            height: high * 2.0,
            corner: 4.0,
        };
        let goal = Figure::Box {
            width: 30.0,
            height: GOAL * 2.0,
            corner: 2.0,
        };
        let scenery = |id: &str, figure: Figure, at: [f32; 2], tone: Tone| {
            Object2::new(Id::new(id), id, figure)
                .at(at)
                .tone(tone)
                .scenery()
        };
        let mut objects = vec![
            scenery("left", goal.clone(), [-wide - 15.0, 0.0], Tone::Series(0)),
            scenery("right", goal, [wide + 15.0, 0.0], Tone::Series(1)),
            scenery("field", field, [0.0; 2], Tone::Quiet),
        ];
        let mut add = |thing: Thing, name: &str, radius: f32, tone: Tone| {
            if let Some(at) = self.place(thing) {
                let figure = Figure::Circle { radius };
                let object = Object2::new(Id::new(name.to_lowercase()), name, figure);
                objects.push(object.at(at).tone(tone).layer(1));
            }
        };
        let (own, other) = if self.client.player() == PLAYERS[0] {
            ("You", "Other player")
        } else {
            ("Other player", "You")
        };
        add(Thing::Player(PLAYERS[0]), own, PLAYER, Tone::Series(0));
        add(Thing::Player(PLAYERS[1]), other, PLAYER, Tone::Series(1));
        add(Thing::Ball, "Ball", BALL, Tone::Neutral);
        self.scene.set(objects)?;
        let [across, down] = self.state.size().unwrap_or([560.0, 400.0]);
        let zoom = (across / (wide * 2.0 + 70.0)).min(down / (high * 2.0 + 20.0));
        self.state.set_camera(Some(Camera2 {
            center: [0.0; 2],
            zoom,
        }));
        Ok(())
    }

    fn words(&self) -> String {
        let status = self.client.status();
        let Some(now) = self.client.latest() else {
            return "Waits for the server".to_owned();
        };
        let [left, right] = now.state.score;
        let wait = if status.waiting { " · waits" } else { "" };
        format!(
            "{left} : {right} · {} ms ahead of the server's word · corrections: {}{wait}",
            status.lead * 1000 / 60,
            status.corrections,
        )
    }
}

impl Pair {
    pub fn new() -> Result<Pair, Box<dyn std::error::Error>> {
        let mut server = Server::new(Rules::new()?, STEP, 1)?;
        for player in PLAYERS {
            server.join(player)?;
        }
        let mut pair = Pair {
            server,
            seats: [
                Seat::new(PLAYERS[0], "pair/one"),
                Seat::new(PLAYERS[1], "pair/two"),
            ],
            line: 1,
            ticks: 0,
            rest: 0.0,
            last: None,
            held: [false; 4],
        };
        for seat in &mut pair.seats {
            seat.draw()?;
        }
        Ok(pair)
    }

    fn hold(&mut self, at: usize, down: bool) {
        if let Some(held) = self.held.get_mut(at) {
            *held = down;
        }
        let way = |low: usize, high: usize| i8::from(self.held[high]) - i8::from(self.held[low]);
        let way = [way(0, 1), way(2, 3)];
        self.seats[0].go(way);
    }

    pub fn rest(&mut self) {
        self.last = None;
        if self.held != [false; 4] {
            self.held = [false; 4];
            self.seats[0].go([0; 2]);
        }
    }

    pub fn frame(&mut self, clock: f64) -> bool {
        let passed = self.last.map_or(0.0, |was| (clock - was).clamp(0.0, 0.25));
        self.last = Some(clock);
        self.rest += passed * 60.0;
        while self.rest >= 1.0 {
            self.rest -= 1.0;
            let made = self.tick();
            debug_assert!(made.is_ok(), "{made:?}");
        }
        for seat in &mut self.seats {
            let drawn = seat.draw();
            debug_assert!(drawn.is_ok(), "{drawn:?}");
        }
        true
    }

    /// A sixtieth of a second on all three computers and on the lines between them.
    fn tick(&mut self) -> Result<(), SimError> {
        self.ticks += 1;
        let now = self.ticks;
        for seat in &mut self.seats {
            let player = seat.client.player();
            for message in seat.up.take(now) {
                self.server.receive(player, message)?;
            }
            for message in seat.down.take(now) {
                seat.client.receive(message)?;
            }
            seat.client.advance(STEP);
            seat.soften();
            if now.is_multiple_of(2) {
                if let Some(message) = seat.client.outgoing() {
                    seat.up.put(now, message, self.line);
                }
                if let Some(message) = self.server.outgoing(player) {
                    seat.down.put(now, message, self.line);
                }
            }
        }
        if now.is_multiple_of(6) {
            self.seats[1].think();
        }
        self.server.advance(STEP);
        Ok(())
    }
}

/// Which of the four ways a key means.
fn way(event: &KeyEvent) -> Option<usize> {
    let mods = event.mods;
    if mods.cmd || mods.ctrl || mods.alt {
        return None;
    }
    match &event.key {
        Key::Left => Some(0),
        Key::Right => Some(1),
        Key::Up => Some(2),
        Key::Down => Some(3),
        Key::Text(t) => ["a", "d", "w", "s"]
            .iter()
            .position(|k| *k == t.to_lowercase()),
        _ => None,
    }
}

fn hold(kit: &Kit, name: &str, label: &str, at: usize) -> El {
    Button::new(name.to_owned())
        .build(kit)
        .key(format!("pair/{at}"))
        .label(label.to_owned())
        .min_w(48.0)
        .on_drag(
            move |app: &mut App, drag: &mut Drag, _: &mut Tx| match drag.phase {
                Phase::Down => app.pair.hold(at, true),
                Phase::Up => app.pair.hold(at, false),
                Phase::Move => {}
            },
        )
}

pub fn view(app: &App, cx: &mut Cx<App>, kit: &Kit, stage: &Stage) -> El {
    let (pair, space) = (&app.pair, kit.ext::<Design>().spacing());
    let words = |words: String| text(words).font(kit.ty.ui).color(kit.c.text_muted).wrap();
    let title = |words: &str| {
        text(words.to_owned())
            .font(kit.ty.ui)
            .color(kit.c.text_base)
    };
    let one = SceneView2::new(
        "Your computer",
        stage,
        |a: &App| &a.pair.seats[0].scene,
        |a| &a.pair.seats[0].state,
        |a| &mut a.pair.seats[0].state,
    )
    .without_toolbar()
    .build(app, cx, kit);
    let two = SceneView2::new(
        "The other computer",
        stage,
        |a: &App| &a.pair.seats[1].scene,
        |a| &a.pair.seats[1].state,
        |a| &mut a.pair.seats[1].state,
    )
    .without_toolbar()
    .build(app, cx, kit);
    let side = |name: &str, scene: El, seat: &Seat| {
        col()
            .grow(1.0)
            .flex_basis(0.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .gap(space.control)
            .child(title(name))
            .child(scene)
            .child(words(seat.words()))
    };
    let both = if app.narrow { col() } else { row() }
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(space.group)
        .child(side(
            "Your computer: you play on the left",
            one,
            &pair.seats[0],
        ))
        .child(side("The other computer", two, &pair.seats[1]))
        .on_key_preview(|a: &mut App, event, _| {
            let Some(at) = way(event) else { return false };
            a.pair.hold(at, true);
            true
        })
        .on_key_up(|a: &mut App, event, _| {
            let Some(at) = way(event) else { return false };
            a.pair.hold(at, false);
            true
        });
    let lines = LINES.map(|(name, ..)| name);
    let lines = SegmentedControl::new(&lines, Some(pair.line))
        .label("Line between the computers")
        .key("pair/line")
        .on_pick(|a: &mut App, at, _| a.pair.line = at.min(LINES.len() - 1))
        .build(kit);
    let controls = row()
        .flex_wrap()
        .gap(space.related)
        .items_center()
        .child(hold(kit, "◀", "Left", 0))
        .child(hold(kit, "▶", "Right", 1))
        .child(hold(kit, "▲", "Up", 2))
        .child(hold(kit, "▼", "Down", 3))
        .child(lines);
    let hint = "Push the ball into the right goal with the buttons, the arrow keys or W, A, S and D. \
                Your own steps show at once on any line.";
    col()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(space.group)
        .child(controls)
        .child(both)
        .child(words(hint.to_owned()))
}
