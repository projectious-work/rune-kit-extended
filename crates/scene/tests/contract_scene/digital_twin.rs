//! `digital-twin@v1`, and the other pages of `scene-gallery`: one plant in four views.

use rune::compose::EffectRegistry;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Env, Mods, PhysicalInput, PhysicalKeyCode, Runtime};
use rune_kit_extended_scene::Tone;
use rune_kit_extended_scene::flat::Figure;
use serde_json::Value;

use crate::app::{App, PAGES, Page, poll, view};
use crate::host::{focus, in_window, press_at, size_of, texts_in};
use crate::support::{click, nodes, rect, settle};

const WIDE: (f32, f32) = (1_280.0, 1_000.0);
const NARROW: (f32, f32) = (390.0, 900.0);

fn gallery(page: Page, look: usize, dark: bool, size: (f32, f32)) -> Runtime<App> {
    let mut app = App::new().unwrap();
    app.stage.install(&mut EffectRegistry::new());
    app.page = page;
    app.look = look;
    app.narrow = size.0 < 600.0;
    let mut rt = Runtime::new(app, view, size, Env::new(dark, 1.0));
    settle(&mut rt);
    rt
}

/// The page with a clock that the test turns.
struct Plant {
    rt: Runtime<App>,
    clock: f64,
}

impl Plant {
    fn new(size: (f32, f32)) -> Self {
        let rt = gallery(Page::Twin, 0, false, size);
        let mut plant = Self { rt, clock: 0.0 };
        plant.run(2.0);
        plant
    }

    /// Lets the clock go on, in steps of a tenth of a second.
    fn run(&mut self, seconds: f64) {
        let end = self.clock + seconds;
        while self.clock < end {
            self.clock += 0.1;
            let clock = self.clock;
            self.rt.update(move |app, tx| {
                poll(app, clock, tx);
            });
            self.rt.frame(0.1);
        }
        settle(&mut self.rt);
    }

    /// The machines: what can be chosen in the scene and has a state.
    fn machines(&self) -> Vec<(Id, String, String, Tone)> {
        let all = self.rt.state.twin.scene.objects().iter();
        all.filter(|object| object.choosable && !object.state.is_empty())
            .map(|o| (o.id.clone(), o.name.clone(), o.state.clone(), o.tone))
            .collect()
    }

    fn state(&self, id: &Id) -> String {
        self.rt.state.twin.scene.get(id).unwrap().state.clone()
    }

    fn choose(&mut self, id: &Id) {
        let object = self.rt.state.twin.scene.get(id).unwrap();
        let [low, high] = object.bounds();
        let middle = [0, 1, 2].map(|at| f32::midpoint(low[at], high[at]));
        let canvas = self.canvas();
        let size = size_of(&self.rt, &canvas);
        let camera = self.rt.state.twin.state.camera();
        let point = camera.to_view(middle, size).expect("before the camera");
        let at = in_window(&self.rt, &canvas, point);
        press_at(&mut self.rt, at);
    }

    fn canvas(&self) -> String {
        format!("{}/canvas", self.rt.state.twin.state.key())
    }

    /// The text in the row of this machine in the table.
    fn row(&self, name: &str) -> Vec<String> {
        let all = texts_in(&self.rt, "twin/grid");
        let found = all.iter().find(|(text, _)| text == name);
        let (_, place) = found.unwrap_or_else(|| panic!("{name} in {all:?}"));
        let middle = place[1] + place[3] / 2.0;
        all.iter()
            .filter(|(text, r)| text != name && r[1] <= middle && middle <= r[1] + r[3])
            .map(|(text, _)| text.clone())
            .collect()
    }

    /// Everything that the plan is made of. Where a choice shows is open, so a test
    /// compares two choices; the clock rests meanwhile.
    fn plan(&self) -> Vec<String> {
        let all = self.rt.elements();
        let root = all
            .iter()
            .find(|e| e.key.as_deref() == Some("twin/gantt"))
            .expect("the plan");
        let inside = format!("{}/", root.path);
        all.iter()
            .filter(|e| !e.exiting && e.path.starts_with(&inside))
            .map(|e| format!("{e:?}"))
            .collect()
    }

    /// The rows of the table that a screen reader calls selected.
    fn selected_rows(&mut self) -> Vec<Value> {
        let all = nodes(&mut self.rt).into_iter();
        all.filter(|n| n["role"] == "row" && n.to_string().contains("\"selected\""))
            .collect()
    }
}

/// `DTW-001`: at several moments every machine has the same state in the scene and in the table.
#[test]
fn dtw001_scene_and_table_show_the_same_reading() {
    let mut plant = Plant::new(WIDE);
    assert_eq!(plant.machines().len(), 5, "five machines");
    let mut states = std::collections::BTreeSet::new();
    for _ in 0..6 {
        for (_, name, state, _) in plant.machines() {
            let row = plant.row(&name);
            let word = |text: &&String| text.chars().any(char::is_alphabetic);
            let same = row
                .iter()
                .filter(word)
                .any(|text| state.contains(text.as_str()));
            assert!(same, "{name}: {state} in the scene, {row:?} in the table");
            states.insert(state);
        }
        plant.run(7.3);
    }
    assert!(states.len() > 1, "the plant lives: {states:?}");
}

/// `DTW-002`, J1.2: a machine that is chosen in the scene is the choice of the one link, of the
/// scene, of the table and of the plan. One that is chosen in the table is the choice of the scene.
#[test]
fn dtw002_j1_a_choice_shows_in_all_views() {
    let mut plant = Plant::new(WIDE);
    let machines = plant.machines();
    let (mut rows, mut plans) = (Vec::new(), Vec::new());
    for (id, ..) in &machines[..2] {
        plant.choose(id);
        assert!(plant.rt.state.twin.link.selection().contains(id), "{id}");
        assert!(plant.rt.state.twin.state.selection().contains(id), "{id}");
        let selected = plant.selected_rows();
        assert_eq!(selected.len(), 1, "one row of the table");
        rows.push(selected[0].clone());
        plans.push(plant.plan());
    }
    assert_ne!(rows[0], rows[1], "another row for another machine");
    assert!(plans[0] != plans[1], "the plan shows another choice");

    let (third, name, ..) = &machines[2];
    let all = texts_in(&plant.rt, "twin/grid");
    let (_, place) = all.iter().find(|(text, _)| text == name).unwrap();
    let at = (place[0] + place[2] / 2.0, place[1] + place[3] / 2.0);
    press_at(&mut plant.rt, at);
    assert!(plant.rt.state.twin.link.selection().contains(third));
    assert!(plant.rt.state.twin.state.selection().contains(third));
}

/// `DTW-002`: a machine that is chosen in the plan shows as chosen in the scene and in the table.
#[test]
fn dtw002_a_choice_in_the_plan_shows_in_the_others() {
    let mut plant = Plant::new(WIDE);
    let rows: Vec<String> = plant
        .rt
        .elements()
        .into_iter()
        .filter_map(|e| e.key)
        .filter(|key| key.starts_with("twin/gantt/row/"))
        .collect();
    assert!(!rows.is_empty(), "the plan has rows");
    let machines: Vec<Id> = plant.machines().into_iter().map(|m| m.0).collect();
    let mut found = 0;
    for key in rows {
        let [left, top, _, height] = rect(&plant.rt, &key);
        press_at(&mut plant.rt, (left + 24.0, top + height / 2.0));
        let chosen = plant.rt.state.twin.link.selection().clone();
        if let Some(id) = machines.iter().find(|id| chosen.contains(*id)) {
            assert!(plant.rt.state.twin.state.selection().contains(id));
            assert_eq!(plant.selected_rows().len(), 1);
            found += 1;
        }
    }
    assert!(found > 0, "no row of the plan chooses a machine");
}

/// `DTW-003`: while the plant rests nothing changes, and afterwards it goes on.
#[test]
fn dtw003_the_user_can_pause() {
    let mut plant = Plant::new(WIDE);
    let look = |plant: &Plant| {
        let twin = &plant.rt.state.twin;
        (format!("{:?}", twin.scene.objects()), twin.pace().0)
    };
    let before = look(&plant);
    plant.run(3.0);
    let running = look(&plant);
    assert_ne!(running.1, before.1);
    click(&mut plant.rt, "twin/run");
    let resting = look(&plant);
    plant.run(20.0);
    assert_eq!(look(&plant), resting);
    click(&mut plant.rt, "twin/run");
    plant.run(3.0);
    assert_ne!(look(&plant).1, resting.1);
}

/// `DTW-003`: the speed can be changed: over the same time of the clock the plant goes farther at
/// one choice than at another. `Twin::pace` counts the steps.
#[test]
fn dtw003_the_user_can_change_the_speed() {
    let mut plant = Plant::new(WIDE);
    let [left, top, width, height] = rect(&plant.rt, "twin/speed");
    let mut went = Vec::new();
    // Three speeds stand side by side.
    for part in [1.0_f32, 3.0, 5.0] {
        press_at(
            &mut plant.rt,
            (left + width * part / 6.0, top + height / 2.0),
        );
        let before = plant.rt.state.twin.pace().0;
        plant.run(4.0);
        went.push(plant.rt.state.twin.pace().0 - before);
    }
    went.sort_unstable();
    assert!(went[0] > 0 && went[2] > went[0] + went[0] / 2, "{went:?}");
}

/// `DTW-003`: a machine is switched off, stays off, and is switched on again. The table says so too.
#[test]
fn dtw003_a_machine_is_switched_off_and_on() {
    let mut plant = Plant::new(WIDE);
    let machines = plant.machines();
    let found = machines.iter().find(|m| m.3 != Tone::Critical);
    let (id, name, ..) = found.expect("a machine that is not broken").clone();
    plant.choose(&id);
    click(&mut plant.rt, "twin/toggle");
    plant.run(1.0);
    let off = plant.state(&id);
    for _ in 0..5 {
        plant.run(4.0);
        assert_eq!(plant.state(&id), off, "it stays off");
    }
    let row = plant.row(&name);
    assert!(
        row.iter()
            .any(|text| !text.is_empty() && off.contains(text.as_str()))
    );
    click(&mut plant.rt, "twin/toggle");
    plant.run(1.0);
    assert_ne!(plant.state(&id), off);
}

/// J1 from end to end, `DTW-003`: find the broken machine by its tone, read the same word in the
/// table, choose it, and repair it.
#[test]
fn dtw003_j1_find_and_repair_the_broken_machine() {
    let mut plant = Plant::new(WIDE);
    let mut broken = None;
    for _ in 0..60 {
        let found = plant.machines().into_iter();
        broken = found.into_iter().find(|m| m.3 == Tone::Critical);
        if broken.is_some() {
            break;
        }
        plant.run(5.0);
    }
    let (id, name, state, _) = broken.expect("a machine breaks within five minutes");
    let row = plant.row(&name);
    assert!(
        row.iter()
            .any(|text| text.chars().any(char::is_alphabetic) && state.contains(text.as_str())),
        "{state}: {row:?}"
    );
    plant.choose(&id);
    assert!(plant.rt.state.twin.link.selection().contains(&id));
    click(&mut plant.rt, "twin/toggle");
    plant.run(0.5);
    let object = plant.rt.state.twin.scene.get(&id).unwrap();
    assert_ne!(object.tone, Tone::Critical);
    assert_ne!(object.state, state);
}

/// `DTW-010`, J2.1: in light and dark and at 390 points the scene stands above, and one of table,
/// chart and plan stands below it; the user changes between them.
#[test]
fn dtw010_j2_one_view_stands_below_the_scene_in_a_narrow_window() {
    let parts = ["twin/grid", "twin/chart", "twin/gantt"];
    let there = |rt: &Runtime<App>| {
        let all = rt.elements();
        let found = parts.iter().filter(|part| {
            let mut keys = all
                .iter()
                .filter(|e| !e.exiting)
                .filter_map(|e| e.key.as_deref());
            keys.any(|key| key == **part || key.starts_with(&format!("{part}/")))
        });
        found.copied().collect::<Vec<&str>>()
    };
    for (look, dark) in [(0, false), (1, true)] {
        let wide = gallery(Page::Twin, look, dark, WIDE);
        assert_eq!(there(&wide), parts, "all three in a wide window");

        let mut rt = gallery(Page::Twin, look, dark, NARROW);
        let canvas = format!("{}/canvas", rt.state.twin.state.key());
        let mut seen = std::collections::BTreeSet::new();
        for part in [1.0_f32, 3.0, 5.0] {
            let [left, top, width, height] = rect(&rt, "twin/part");
            assert!(left >= 0.0 && left + width <= 390.5);
            press_at(&mut rt, (left + width * part / 6.0, top + height / 2.0));
            let now = there(&rt);
            assert_eq!(now.len(), 1, "one below the scene: {now:?}");
            let scene = rect(&rt, &canvas);
            assert!(scene[0] >= 0.0 && scene[0] + scene[2] <= 390.5);
            let all = rt.elements();
            let below = all.iter().find(|e| e.key.as_deref() == Some(now[0]));
            let below = below.unwrap_or_else(|| panic!("{} itself", now[0]));
            assert!(below.rect[1] >= scene[1] + scene[3] - 1.0);
            seen.extend(now);
        }
        assert_eq!(seen.len(), 3, "{seen:?}");
    }
}

/// `SCV-050`: each page has a stable key, and its scene lies inside of the window, in both looks and
/// at both widths.
#[test]
fn scv050_every_page_shows_its_scene() {
    let mut pages: Vec<&str> = PAGES.iter().map(|(_, name)| *name).collect();
    pages.sort_unstable();
    pages.dedup();
    assert_eq!(pages.len(), PAGES.len(), "a key for each page");
    for (page, name) in PAGES {
        for (look, dark) in [(0, false), (1, true)] {
            for size in [WIDE, NARROW] {
                let rt = gallery(page, look, dark, size);
                let canvases: Vec<[f32; 4]> = rt
                    .elements()
                    .into_iter()
                    .filter(|e| e.key.as_deref().is_some_and(|key| key.ends_with("/canvas")))
                    .map(|e| e.rect)
                    .collect();
                assert!(!canvases.is_empty(), "{name} at {}", size.0);
                for [left, _, width, height] in canvases {
                    assert!(width > 50.0 && height > 50.0, "{name}");
                    assert!(left >= -0.5 && left + width <= size.0 + 0.5, "{name}");
                }
            }
        }
    }
}

/// `SCV-050`: the keys `page/<name>` change the page.
#[test]
fn scv050_the_pages_are_reached_by_their_keys() {
    let mut rt = gallery(Page::Flat, 0, false, WIDE);
    for (page, name) in PAGES {
        click(&mut rt, &format!("page/{name}"));
        assert!(rt.state.page == page, "{name}");
    }
}

/// The page of the game with a clock that the test turns.
struct Play {
    rt: Runtime<App>,
    clock: f64,
}

impl Play {
    fn new() -> Self {
        let rt = gallery(Page::Game, 0, false, WIDE);
        let mut play = Self { rt, clock: 0.0 };
        play.run(30);
        play
    }

    fn at(&self) -> [f32; 2] {
        let player = Id::new("player");
        self.rt.state.game.scene.get(&player).unwrap().at
    }

    /// Lets so many frames pass and gives the highest place of the player.
    fn run(&mut self, frames: usize) -> f32 {
        let mut top = self.at()[1];
        for _ in 0..frames {
            self.clock += 1.0 / 30.0;
            let now = self.clock;
            self.rt.update(move |app, tx| {
                poll(app, now, tx);
            });
            self.rt.frame(1.0 / 30.0);
            top = top.max(self.at()[1]);
        }
        top
    }

    /// The pieces of the pictures that the scene shows now.
    fn parts(&self) -> Vec<[u32; 4]> {
        let all = self.rt.state.game.scene.objects().iter();
        all.filter_map(|object| match object.figure {
            Figure::Sprite { part, .. } => Some(part),
            _ => None,
        })
        .collect()
    }

    fn buttons(&self) -> Vec<String> {
        let keys = self.rt.elements().into_iter().filter_map(|e| e.key);
        keys.filter(|key| {
            key.strip_prefix("game/")
                .is_some_and(|number| number.parse::<u32>().is_ok())
        })
        .collect()
    }

    fn hold(&mut self, key: &str, down: bool) {
        let [x, y, width, height] = rect(&self.rt, key);
        let (x, y) = (x + width / 2.0, y + height / 2.0);
        if down {
            self.rt.pointer_move(x, y);
            self.rt.pointer_down(x, y);
        } else {
            self.rt.pointer_up(x, y);
        }
    }

    fn key(&mut self, key: PhysicalKeyCode, pressed: bool) {
        self.rt.physical_input(PhysicalInput::Key {
            key,
            mods: Mods::default(),
            pressed,
            repeat: false,
            text: None,
            consumed_mods: Mods::default(),
        });
    }
}

/// `GBL-040`, J1.1: the page of the game is played with buttons, for pointer and touch: held, one
/// walks to the left, one to the right, and one jumps.
#[test]
fn gbl040_the_game_is_played_with_buttons() {
    let mut play = Play::new();
    let start = play.at();
    play.run(30);
    let rest = play.at();
    assert!((rest[0] - start[0]).abs() < 0.01, "it stands at first");
    let (mut left, mut right, mut jump) = (false, false, false);
    for key in play.buttons() {
        let before = play.at();
        play.hold(&key, true);
        let top = play.run(30);
        play.hold(&key, false);
        play.run(60);
        left |= play.at()[0] < before[0] - 0.1;
        right |= play.at()[0] > before[0] + 0.1;
        jump |= top > before[1] + 0.1;
    }
    assert!(left && right && jump, "{left} {right} {jump}");
}

/// `GBL-040`, J1.1: keys walk and jump as well. The contract does not name them, so the usual ones
/// are tried, after a press on the scene and after Tab. Everything that a key does here, a button of
/// the test before does too (operability).
#[test]
fn gbl040_the_game_is_played_with_keys() {
    let (mut left, mut right, mut jump) = (false, false, false);
    for by_tab in [false, true] {
        let mut play = Play::new();
        if by_tab {
            focus(&mut play.rt, "game");
        } else {
            let canvas = format!("{}/canvas", play.rt.state.game.state.key());
            let [x, y, width, height] = rect(&play.rt, &canvas);
            press_at(&mut play.rt, (x + width / 2.0, y + height / 2.0));
        }
        for key in [
            PhysicalKeyCode::ArrowRight,
            PhysicalKeyCode::ArrowLeft,
            PhysicalKeyCode::ArrowUp,
            PhysicalKeyCode::Space,
            PhysicalKeyCode::KeyD,
            PhysicalKeyCode::KeyA,
            PhysicalKeyCode::KeyW,
        ] {
            let before = play.at();
            play.key(key, true);
            let top = play.run(30);
            play.key(key, false);
            play.run(60);
            left |= play.at()[0] < before[0] - 0.1;
            right |= play.at()[0] > before[0] + 0.1;
            jump |= top > before[1] + 0.1;
        }
    }
    assert!(left && right && jump, "{left} {right} {jump}");
}

/// `GBL-040`: the pictures move: while one walks, the scene shows other pieces of its pictures.
#[test]
fn gbl040_the_pictures_move() {
    let mut play = Play::new();
    let mut seen = std::collections::BTreeSet::from([play.parts()]);
    for key in play.buttons() {
        play.hold(&key, true);
        for _ in 0..30 {
            play.run(1);
            seen.insert(play.parts());
        }
        play.hold(&key, false);
        play.run(30);
    }
    assert!(seen.iter().any(|parts| !parts.is_empty()), "pictures");
    assert!(seen.len() > 1, "always the same pieces");
}

/// `GBL-040`, J1.2: one button repeats the round: after a walk the player walks again, though nothing
/// is held. The contract names neither the button nor its words; a button that walks while it is held
/// is not the one.
#[test]
fn gbl040_the_last_round_is_repeated() {
    let mut repeats = false;
    for index in 0..Play::new().buttons().len() {
        let mut play = Play::new();
        let buttons = play.buttons();
        // A short round: each of the other buttons for one second.
        for key in buttons.iter().filter(|key| **key != buttons[index]) {
            play.hold(key, true);
            play.run(30);
            play.hold(key, false);
            play.run(15);
        }
        let before = play.at()[0];
        play.hold(&buttons[index], true);
        play.run(1);
        play.hold(&buttons[index], false);
        let (mut low, mut high) = (before, before);
        // What a walk of one frame leaves behind is small; a repeated walk of a second is not.
        play.run(10);
        let settled = play.at()[0];
        for _ in 0..150 {
            play.run(1);
            let x = play.at()[0];
            (low, high) = (low.min(x), high.max(x));
        }
        repeats |= (high - settled).max(settled - low) > 0.1;
    }
    assert!(repeats, "no button repeats the round");
}
