//! The kinds of charts that spreadsheets have (`spreadsheet-charts@v1`) without a window. It also
//! writes pictures to `target/gallery/spreadsheet-charts/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-special", feature = "charts-financial"))]

use std::path::Path;

use rune_kit_extended::model::chart::{ChartSpec, FinancialSpec, PieRest, SpecialSpec, Stacking};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    ChartState, ChartView, FinancialChart, FinancialState, SpecialChart, SpecialState,
};

#[path = "../examples/gallery/spreadsheet/data.rs"]
mod data;

use data::Toward;

/// Large, but there is one for each test.
#[allow(clippy::large_enum_variant)]
enum Shown {
    Core(ChartState),
    Special(SpecialState),
    Prices(FinancialState),
}

impl From<ChartSpec> for Shown {
    fn from(spec: ChartSpec) -> Shown {
        Shown::Core(ChartState::new("chart", spec).unwrap())
    }
}

impl From<SpecialSpec> for Shown {
    fn from(spec: SpecialSpec) -> Shown {
        Shown::Special(SpecialState::new("chart", spec))
    }
}

impl From<FinancialSpec> for Shown {
    fn from(spec: FinancialSpec) -> Shown {
        Shown::Prices(FinancialState::new("chart", spec).unwrap())
    }
}

struct App {
    shown: Shown,
    dark: bool,
    size: [f32; 2],
}

macro_rules! part {
    ($kind:ident, $state:ty, $get:ident, $get_mut:ident) => {
        fn $get(app: &App) -> &$state {
            match &app.shown {
                Shown::$kind(state) => state,
                _ => unreachable!(),
            }
        }

        fn $get_mut(app: &mut App) -> &mut $state {
            match &mut app.shown {
                Shown::$kind(state) => state,
                _ => unreachable!(),
            }
        }
    };
}

part!(Core, ChartState, core, core_mut);
part!(Special, SpecialState, special, special_mut);
part!(Prices, FinancialState, prices, prices_mut);

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let chart = match &app.shown {
        Shown::Core(_) => ChartView::new(core, core_mut).build(app, &kit),
        Shown::Special(_) => SpecialChart::new(special, special_mut).build(app, &kit),
        Shown::Prices(_) => FinancialChart::new(prices, prices_mut).build(app, &kit),
    };
    let [wide, high] = app.size;
    let page = col()
        .key("page")
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .padding(8.0);
    page.child(col().size(wide - 16.0, high - 16.0).child(chart))
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

fn run(shown: impl Into<Shown>, size: [f32; 2], dark: bool) -> Runtime<App> {
    let app = App {
        shown: shown.into(),
        dark,
        size,
    };
    let mut rt = Runtime::new(app, view, (size[0], size[1]), Env::new(false, 1.0));
    // The sizes of the chart are known after a layout and a second build.
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

fn tree(rt: &mut Runtime<App>) -> String {
    rt.accessibility_json().to_string()
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(rt: &mut Runtime<App>, name: &str, size: (u32, u32)) {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let atlas = &rt.text.atlas;
    let scene = Scene::new(&rt.instances, atlas, &rt.images, size, rt.clear_color())
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/spreadsheet-charts");
    std::fs::create_dir_all(&folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, &pixels);
    std::fs::write(folder.join(name), png.unwrap()).unwrap();
}

/// All samples of the gallery by their names.
fn samples() -> Vec<(String, Shown)> {
    let mut all: Vec<(String, Shown)> = vec![
        (
            "up".into(),
            data::visitors(Toward::Up, Stacking::None).into(),
        ),
        (
            "right".into(),
            data::visitors(Toward::Right, Stacking::None).into(),
        ),
        (
            "left".into(),
            data::visitors(Toward::Left, Stacking::None).into(),
        ),
        (
            "left-stacked".into(),
            data::visitors(Toward::Left, Stacking::Values).into(),
        ),
        (
            "left-shares".into(),
            data::visitors(Toward::Left, Stacking::Shares).into(),
        ),
        ("climate".into(), data::climate().into()),
        ("stock".into(), data::stock().into()),
        ("energy".into(), data::energy(Stacking::Values).into()),
        (
            "energy-shares".into(),
            data::energy(Stacking::Shares).into(),
        ),
        ("river".into(), data::river().into()),
        ("prices".into(), data::prices(false).into()),
        ("prices-volume".into(), data::prices(true).into()),
        ("garden".into(), data::garden().unwrap().into()),
        ("budget".into(), data::budget().unwrap().into()),
        ("travel".into(), data::travel().unwrap().into()),
        (
            "pie-of-pie".into(),
            data::languages(PieRest::Pie).unwrap().into(),
        ),
        (
            "bar-of-pie".into(),
            data::languages(PieRest::Bar).unwrap().into(),
        ),
        ("bicycles".into(), data::bicycles().unwrap().into()),
        ("hill".into(), data::hill().unwrap().into()),
        ("throws".into(), data::throws().unwrap().into()),
    ];
    for at in 0..data::TRENDS.len() {
        all.push((format!("trend-{at}"), data::trend(at).unwrap().into()));
    }
    all
}

/// Pictures of all samples: plain, and with the readout of an item.
fn pictures(look: &str, size: (u32, u32), dark: bool) {
    for (name, shown) in samples() {
        let mut rt = run(shown, [size.0 as f32, size.1 as f32], dark);
        save(&mut rt, &format!("{name}-{look}.png"), size);
        rt.click("chart/plot");
        settle(&mut rt);
        press(&mut rt, Key::Escape);
        press(&mut rt, Key::Right);
        press(&mut rt, Key::Right);
        save(&mut rt, &format!("{name}-{look}-item.png"), size);
    }
}

#[test]
fn pictures_in_light() {
    pictures("light", (720, 420), false);
}

#[test]
fn pictures_in_dark() {
    pictures("dark", (720, 420), true);
}

#[test]
fn pictures_at_the_width_of_a_phone() {
    pictures("narrow", (360, 420), false);
}
