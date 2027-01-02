//! The state of the example, its pages and what happens with time.

use std::time::Duration;

use rune_kit_extended::rune::{Cx, El, Tx, col, row};
use rune_kit_extended::rune_kit::{Button, ButtonVariant, KitEnv, SegmentedControl};
use rune_kit_extended::view::theme_projectious::{self, AppearanceChoice};
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended_scene::Stage;

#[path = "bodies.rs"]
mod bodies;
#[path = "charts.rs"]
mod charts;
#[path = "game.rs"]
mod game;
#[path = "land.rs"]
mod land;
#[path = "pair.rs"]
mod pair;
#[path = "playground.rs"]
mod playground;
#[path = "soft.rs"]
mod soft;
#[path = "trial.rs"]
mod trial;
#[path = "twin.rs"]
mod twin;

pub use trial::Drawn;

/// The pages in the order of their buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Twin,
    Solid,
    Flat,
    Charts,
    Game,
    Playground,
    Soft,
    Land,
    Pair,
    Trial,
}

pub const PAGES: [(Page, &str); 10] = [
    (Page::Twin, "Digital twin"),
    (Page::Solid, "3D scene"),
    (Page::Flat, "2D scene"),
    (Page::Charts, "3D charts"),
    (Page::Game, "Game"),
    (Page::Playground, "Playground"),
    (Page::Soft, "Soft bodies"),
    (Page::Land, "Large world"),
    (Page::Pair, "Together"),
    (Page::Trial, "Trial"),
];

const LOOKS: [(&str, AppearanceChoice); 3] = [
    ("System", AppearanceChoice::System),
    ("Light", AppearanceChoice::Light),
    ("Dark", AppearanceChoice::NavyDark),
];

pub struct App {
    pub stage: Stage,
    pub page: Page,
    /// Which of [`LOOKS`].
    pub look: usize,
    /// Whether the window has the width of a phone.
    pub narrow: bool,
    pub office: bodies::Office,
    pub charts: charts::Charts,
    pub game: game::Game,
    pub soft: soft::Soft,
    pub land: land::Land,
    pub pair: pair::Pair,
    pub playground: playground::Playground,
    pub twin: twin::Twin,
    pub trial: trial::Trial,
}

impl App {
    pub fn new() -> Result<App, Box<dyn std::error::Error>> {
        Ok(App {
            stage: Stage::new(),
            page: Page::Twin,
            look: 0,
            narrow: false,
            office: bodies::Office::new()?,
            charts: charts::Charts::new()?,
            game: game::Game::new()?,
            soft: soft::Soft::new()?,
            land: land::Land::new()?,
            pair: pair::Pair::new()?,
            playground: playground::Playground::new()?,
            twin: twin::Twin::new()?,
            trial: trial::Trial::new(),
        })
    }
}

/// Runs once per frame and at each wake. What does not show rests, and then nothing is drawn.
pub fn poll(app: &mut App, clock: f64, tx: &mut Tx) -> bool {
    if app.page != Page::Game {
        app.game.rest();
    }
    if app.page != Page::Playground {
        app.playground.rest();
    }
    if app.page != Page::Twin {
        app.twin.rest();
    }
    if app.page != Page::Soft {
        app.soft.rest();
    }
    if app.page != Page::Land {
        app.land.rest();
    }
    if app.page != Page::Pair {
        app.pair.rest();
    }
    if app.page != Page::Trial {
        app.trial.rest();
    }
    let moves = match app.page {
        Page::Game => app.game.frame(clock),
        Page::Playground => app.playground.frame(clock),
        Page::Twin => app.twin.frame(clock),
        Page::Soft => app.soft.frame(clock),
        Page::Land => app.land.frame(clock),
        Page::Pair => app.pair.frame(clock),
        Page::Trial => app.trial.frame(clock),
        _ => return false,
    };
    if moves || app.page != Page::Trial {
        tx.wake_after(Duration::ZERO);
    }
    moves
}

pub fn view(app: &App, cx: &mut Cx<App>) -> El {
    let (_, choice) = LOOKS.get(app.look).copied().unwrap_or(LOOKS[0]);
    let kit = theme_projectious::kit(choice, &KitEnv::of(cx));
    let space = kit.ext::<Design>().spacing();
    let pages = PAGES.into_iter().map(|(page, name)| {
        let variant = if page == app.page {
            ButtonVariant::Contrast
        } else {
            ButtonVariant::Ghost
        };
        Button::new(name)
            .variant(variant)
            .pressed(page == app.page)
            .on_press(move |a: &mut App| a.page = page)
            .build(&kit)
            .key(format!("page/{name}"))
    });
    let looks = LOOKS.map(|(name, _)| name);
    let looks = SegmentedControl::new(&looks, Some(app.look))
        .label("Appearance")
        .key("look")
        .on_pick(|a: &mut App, at, _| a.look = at)
        .build(&kit);
    let bar = if app.narrow {
        col()
    } else {
        row().items_center()
    }
    .self_stretch()
    .justify_between()
    .gap(space.related)
    .child(
        row()
            .flex_wrap()
            .min_w(0.0)
            .gap(space.hairline)
            .children(pages),
    )
    .child(looks);
    let stage = &app.stage;
    let page = match app.page {
        Page::Twin => twin::view(app, cx, &kit, stage),
        Page::Solid => bodies::solid_view(app, cx, &kit, stage),
        Page::Flat => bodies::flat_view(app, cx, &kit, stage),
        Page::Charts => charts::view(app, cx, &kit, stage),
        Page::Game => game::view(app, cx, &kit, stage),
        Page::Soft => soft::view(app, cx, &kit, stage),
        Page::Land => land::view(app, cx, &kit, stage),
        Page::Pair => pair::view(app, cx, &kit, stage),
        Page::Playground => playground::view(app, cx, &kit, stage),
        Page::Trial => trial::view(app, cx, &kit, stage),
    };
    col()
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .padding(if app.narrow { space.group } else { space.panel })
        .gap(space.group)
        .on_layout_tx(move |a: &mut App, [_, _, width, height], _| {
            a.narrow = width < 760.0;
            a.trial.window([width, height]);
        })
        .child(bar)
        .child(page)
}
