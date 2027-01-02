//! The example `scene-gallery`: every page draws, and what is chosen in one view of the digital
//! twin is chosen in all of them.

#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

mod common;

#[path = "../examples/scene-gallery/app.rs"]
#[allow(dead_code)]
mod app;

// The program reads its frames, the tests do not.
#[allow(unused_imports)]
use app::Drawn;

#[cfg(not(target_os = "linux"))]
use app::Sounds;
use app::{App, PAGES, Page};
use common::Window;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::compose::EffectRegistry;
use rune_kit_extended::rune::{Env, Runtime};
#[cfg(not(target_os = "linux"))]
use rune_kit_extended_devices::Speaker;

fn on_page(page: Page, look: usize) -> App {
    let mut app = App::new().unwrap();
    (app.page, app.look) = (page, look);
    app
}

/// Seconds of the pages that move, without a clock.
fn play(app: &mut App, seconds: f64) {
    for frame in 0..(seconds * 60.0) as u32 {
        let clock = f64::from(frame) / 60.0;
        match app.page {
            Page::Twin => app.twin.frame(clock),
            Page::Game => app.game.frame(clock),
            Page::Playground => app.playground.frame(clock),
            Page::Yard => app.yard.frame(clock),
            Page::Cave => app.cave.frame(clock),
            Page::Soft => app.soft.frame(clock),
            Page::Land => app.land.frame(clock),
            Page::Pair => app.pair.frame(clock),
            _ => return,
        };
    }
}

fn pictures(page: Page) {
    let name = PAGES.iter().find(|(own, _)| *own == page).unwrap().1;
    let name = name.to_lowercase().replace(' ', "-");
    for (look, theme, size) in [
        (1, "light", (1200, 800)),
        (2, "dark", (1200, 800)),
        (1, "narrow", (390, 844)),
    ] {
        let app = on_page(page, look);
        let stage = app.stage.clone();
        let Some(mut window) =
            Window::new(app, app::view, &stage, size, look == 2, common::sharp())
        else {
            return;
        };
        // The camera of the game follows the size of the canvas.
        window.settled();
        play(&mut window.rt.state, 2.0);
        let pixels = window.settled();
        window.save(&pixels, &format!("page-{name}-{theme}"));
        let first = window.at(&pixels, 1.0, 1.0);
        let differs = pixels.chunks(4).filter(|p| p[..3] != first).count();
        assert!(
            differs > pixels.len() / 400,
            "{name}, {theme}: nothing drawn"
        );
    }
}

#[test]
fn dtw010_the_pictures_of_the_digital_twin() {
    pictures(Page::Twin);
}

#[test]
fn scv050_the_pictures_of_the_scenes() {
    pictures(Page::Solid);
    pictures(Page::Flat);
}

#[test]
fn ctd012_the_pictures_of_the_charts() {
    pictures(Page::Charts);
}

#[test]
fn gbl040_the_pictures_of_the_game() {
    pictures(Page::Game);
    pictures(Page::Trial);
}

#[test]
fn stg040_the_pictures_of_the_playground() {
    pictures(Page::Playground);
}

/// Lets the playground go on, and looks at it at the end.
fn go(window: &mut Window<App>, from: f64, seconds: f64, name: &str) -> f64 {
    for frame in 0..(seconds * 60.0) as u32 {
        let clock = from + f64::from(frame + 1) / 60.0;
        window.rt.state.playground.frame(clock);
    }
    let pixels = window.settled();
    window.save(&pixels, &format!("playground-{name}"));
    from + seconds
}

#[test]
fn stg041_a_walk_a_drive_and_back_in_time() {
    let app = on_page(Page::Playground, 1);
    let stage = app.stage.clone();
    let size = (1200, 800);
    let Some(mut window) = Window::new(app, app::view, &stage, size, false, common::sharp()) else {
        return;
    };
    window.settled();
    let hold = |window: &mut Window<App>, key: u16, down: bool| {
        window.rt.state.playground.hold(key, down);
    };
    let words = |window: &Window<App>| window.rt.state.playground.words();
    let mut clock = go(&mut window, 0.0, 1.0, "1-start");
    assert!(words(&window).starts_with("On foot"), "{}", words(&window));
    hold(&mut window, 3, true);
    clock = go(&mut window, clock, 0.6, "2-walk");
    hold(&mut window, 3, false);
    clock = go(&mut window, clock, 0.2, "3-near");
    assert!(words(&window).starts_with("Press E"), "{}", words(&window));
    hold(&mut window, 5, true);
    hold(&mut window, 5, false);
    hold(&mut window, 1, true);
    clock = go(&mut window, clock, 1.5, "4-drive");
    assert!(words(&window).contains("km/h"), "{}", words(&window));
    clock = go(&mut window, clock, 1.7, "5-bridge");
    clock = go(&mut window, clock, 1.5, "6-over");
    hold(&mut window, 1, false);
    hold(&mut window, 6, true);
    clock = go(&mut window, clock, 4.0, "7-back");
    assert!(
        words(&window).starts_with("Going back · 0.0"),
        "{}",
        words(&window)
    );
    hold(&mut window, 6, false);
    go(&mut window, clock, 0.5, "8-again");
    assert!(words(&window).starts_with("On foot"), "{}", words(&window));
}

#[test]
fn lsc001_the_pictures_of_the_courtyard() {
    pictures(Page::Yard);
}

#[test]
fn lsc001_the_pictures_of_the_courtyard_in_the_evening_and_at_night() {
    for (time, name) in [(1, "evening"), (2, "night")] {
        let mut app = on_page(Page::Yard, 1);
        (app.yard.time, app.yard.follows) = (time, time == 2);
        let stage = app.stage.clone();
        let size = (1200, 800);
        let Some(mut window) = Window::new(app, app::view, &stage, size, false, common::sharp())
        else {
            return;
        };
        window.settled();
        play(&mut window.rt.state, 1.5);
        let pixels = window.settled();
        window.save(&pixels, &format!("page-courtyard-{name}"));
    }
}

#[test]
fn slt030_the_pictures_of_the_cave() {
    pictures(Page::Cave);
}

#[cfg(not(target_os = "linux"))]
fn hears(app: &App) {
    let speaker = Speaker::to_memory(24_000).unwrap();
    let mut sounds = Sounds::with(speaker, 0).unwrap();
    let heard = app.cave.listen(&mut sounds, 24_000);
    let loud = |side: usize| heard.iter().map(|s| s[side].abs()).fold(0.0, f32::max);
    assert!(loud(0) > 0.01 && loud(0) <= 1.0, "{}", loud(0));
    // All others are to the right of it or as far to both sides.
    assert!(loud(1) > loud(0) * 0.5);
}

#[test]
fn slt031_someone_walks_to_the_crystals_and_hears_them() {
    let mut app = on_page(Page::Cave, 1);
    let crystals: Vec<[f32; 2]> = {
        let all = app.cave.scene.objects().iter();
        let all = all.filter(|o| o.id.as_str().starts_with("crystal"));
        all.map(|o| o.at).collect()
    };
    assert_eq!(crystals.len(), 7);
    let mut clock = 0.0;
    let mut pass = |app: &mut App, seconds: f64| {
        for _ in 0..(seconds * 60.0) as u32 {
            clock += 1.0 / 60.0;
            app.cave.frame(clock);
        }
    };
    // The nearest crystal is in the same part of the cave, below the start.
    let first = crystals.iter().find(|at| at[0] < 5.0 && at[1] < 10.0);
    app.cave.go(*first.unwrap());
    pass(&mut app, 4.0);
    assert!(
        app.cave.score().starts_with("1 of 7"),
        "{}",
        app.cave.score()
    );
    #[cfg(not(target_os = "linux"))]
    hears(&app);
}

#[test]
fn sft020_the_pictures_of_the_soft_bodies() {
    pictures(Page::Soft);
}

#[test]
fn lwd030_the_pictures_of_the_large_world() {
    pictures(Page::Land);
}

#[test]
fn plt040_the_pictures_of_playing_together() {
    pictures(Page::Pair);
}

fn run(page: Page) -> Runtime<App> {
    let app = on_page(page, 1);
    app.stage.install(&mut EffectRegistry::new());
    let mut rt = Runtime::new(app, app::view, (1200.0, 800.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    for _ in 0..20 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

#[test]
fn dtw002_one_selection_for_scene_table_chart_and_plan() {
    let mut rt = run(Page::Twin);
    click(&mut rt, "twin/scene/objects");
    click(&mut rt, "twin/scene/object/1");
    let chosen =
        |rt: &Runtime<App>| -> Vec<Id> { rt.state.twin.link.selection().iter().cloned().collect() };
    assert_eq!(chosen(&rt), [Id::new("mill")]);
    assert_eq!(rt.state.twin.views(), ["mill"; 3], "table, chart and plan");
    // The switch of the chosen machine is there and works.
    click(&mut rt, "twin/toggle");
    play(&mut rt.state, 0.5);
    settle(&mut rt);
    assert!(
        rt.accessibility_json()
            .to_string()
            .contains("Switch on Mill")
    );
}

#[test]
fn dtw003_pause_speed_and_the_switch_of_a_machine() {
    let mut rt = run(Page::Twin);
    let steps = |rt: &mut Runtime<App>| {
        let before = rt.state.twin.pace().0;
        play(&mut rt.state, 1.0);
        rt.state.twin.pace().0 - before
    };
    let usual = steps(&mut rt);
    assert!(usual > 0);
    click(&mut rt, "twin/run");
    assert_eq!(steps(&mut rt), 0, "it stands still");
    click(&mut rt, "twin/run");
    rt.click_by_role_in("twin/speed", "radio", "4×");
    settle(&mut rt);
    assert_eq!(rt.state.twin.pace().1, 4.0);
    assert!(steps(&mut rt) > 3 * usual);
    // The machine that broke down runs again after its repair.
    click(&mut rt, "twin/scene/objects");
    let says = |rt: &Runtime<App>, words: &str| rt.accessibility_json().to_string().contains(words);
    let broken = (0..5).find(|at| {
        click(&mut rt, &format!("twin/scene/object/{at}"));
        says(&rt, "Repair ")
    });
    assert!(broken.is_some(), "one machine is broken");
    click(&mut rt, "twin/toggle");
    play(&mut rt.state, 0.1);
    settle(&mut rt);
    assert!(says(&rt, "Switch off ") && !says(&rt, "Repair "));
}

#[test]
fn fcm012_the_picture_of_the_tool_that_flies() {
    let app = on_page(Page::Yard, 1);
    let stage = app.stage.clone();
    let size = (1200, 800);
    let Some(mut window) = Window::new(app, app::view, &stage, size, false, common::sharp()) else {
        return;
    };
    window.settled();
    window.rt.click("yard/fly");
    let pixels = window.settled();
    window.save(&pixels, "page-courtyard-fly");
}

/// How long a frame of the large world takes, with loading: `cargo test --release -- --ignored
/// --nocapture lwd_speed`.
#[test]
#[ignore = "a measurement, not a check"]
#[allow(clippy::disallowed_methods, reason = "it measures real time")]
fn lwd_speed() {
    let mut app = on_page(Page::Land, 1);
    let mut times: Vec<f64> = (0..1_200_u32)
        .map(|n| {
            let start = std::time::Instant::now();
            app.land.frame(f64::from(n) / 60.0);
            start.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    let first = times.drain(..180).fold(0.0, f64::max);
    times.sort_by(f64::total_cmp);
    println!(
        "first three seconds: at most {first:.1} ms; then half below {:.2} ms, at most {:.1} ms",
        times[times.len() / 2],
        times[times.len() - 1]
    );
}
