//! Statistical charts (`statistical-charts@v2`) without a window: journeys J1 to J4. It also
//! writes pictures to `target/gallery/statistical-charts/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "charts-statistical")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, Loadable, ModelError};
use rune_kit_extended::model::chart::{
    Binning, BoxGroup, ColorScale, Figures, HeatAxis, HeatCell, HeatData, Heatmap, ParetoItem,
    StatSpec, WaterfallKind, WaterfallStep,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{
    Cx, El, Env, Key, KeyEvent, Mods, Runtime, ScrollSpec, WheelEvent, col, el, row,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    StatItem, StatisticalChart, StatisticalEvent, StatisticalState,
};
use rune_kit_extended::view::messages::Messages;
use serde_json::Value;

const SIZE: (u32, u32) = (800, 600);

struct App {
    chart: StatisticalState,
    events: Vec<StatisticalEvent>,
    data: Loadable<()>,
    dark: bool,
    size: [f32; 2],
}

/// A page that scrolls, with the chart beside another element above much room.
fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let chart = StatisticalChart::new(|a: &App| &a.chart, |a: &mut App| &mut a.chart)
        .data(app.data.clone())
        .on_event(|a: &mut App, event, _| a.events.push(event));
    let boxed = col()
        .size(app.size[0], app.size[1])
        .child(chart.build(app, &kit));
    col()
        .key("page")
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .scroll(ScrollSpec::default())
        .child(row().padding(8.0).child(boxed).child(el().w(16.0)))
        .child(el().h(900.0))
}

fn some(values: &[f64]) -> Vec<Option<f64>> {
    values.iter().copied().map(Some).collect()
}

fn histogram() -> StatSpec {
    let mut values = Vec::new();
    // A hump around 50, the same every time.
    for i in 0..400_u32 {
        let v = f64::from((i * 37) % 101 + (i * 53) % 89) / 2.0 + 3.0;
        values.push(Some(v));
    }
    values.extend([None, Some(f64::NAN)]);
    let binning = Binning::Width {
        width: 10.0,
        origin: 0.0,
    };
    StatSpec::histogram("Response times", values, binning)
        .x_title("Milliseconds")
        .y_title("Requests")
}

fn boxes() -> StatSpec {
    let group =
        |id: &str, title: &str, values: Vec<Option<f64>>| BoxGroup::new(Id::new(id), title, values);
    StatSpec::box_plot(
        "Delivery days",
        vec![
            group(
                "n",
                "North",
                some(&[5.0, 1.0, 40.0, 3.0, 2.0, 4.0, 8.0, 6.0, 7.0]),
            ),
            group("s", "South", some(&[10.0, 12.0, 15.0, 18.0, 22.0, 25.0])),
            group("w", "West", vec![None]),
            group(
                "e",
                "East",
                some(&[14.0, 15.0, 16.0, 17.0, -2.0, 33.0, 35.0]),
            ),
        ],
    )
    .y_title("Days")
}

fn heat(scale: ColorScale) -> StatSpec {
    let names = |of: &[&str]| HeatAxis::Categories(of.iter().map(|n| (*n).to_owned()).collect());
    let mut cells = Vec::new();
    for row in 0..4 {
        for column in 0..5 {
            let value = f64::from((column as i32 - 2) * 3 + row as i32);
            // One cell is not listed, one is not finite, one is zero.
            match (column, row) {
                (4, 3) => {}
                (3, 2) => cells.push(HeatCell {
                    column,
                    row,
                    value: Some(f64::INFINITY),
                }),
                _ => cells.push(HeatCell {
                    column,
                    row,
                    value: Some(value),
                }),
            }
        }
    }
    let map = Heatmap {
        columns: names(&["Mon", "Tue", "Wed", "Thu", "Fri"]),
        rows: names(&["North", "South", "West", "East"]),
        data: HeatData::Values(cells.into()),
        scale,
    };
    StatSpec::heatmap("Change against plan", map)
        .x_title("Day")
        .y_title("Region")
}

fn counts() -> StatSpec {
    let edges = |step: f64, n: u32| HeatAxis::Edges((0..=n).map(|i| f64::from(i) * step).collect());
    let points: Vec<Option<(f64, f64)>> = (0..600_u32)
        .map(|i| {
            let x = f64::from((i * 37) % 101 + (i * 13) % 61) / 16.0;
            let y = f64::from((i * 53) % 89 + (i * 7) % 43) / 2.0;
            Some((x, y))
        })
        .chain([None])
        .collect();
    let map = Heatmap {
        columns: edges(1.0, 10),
        rows: edges(10.0, 6),
        data: HeatData::Points(points.into()),
        scale: ColorScale::Sequential,
    };
    StatSpec::heatmap("Orders by hour and size", map)
        .x_title("Hours")
        .y_title("Size")
}

fn waterfall() -> StatSpec {
    let step = WaterfallStep::new;
    let change = |v| WaterfallKind::Change(Some(v));
    StatSpec::waterfall(
        "Cash in the quarter",
        vec![
            step("Start", WaterfallKind::Start(120.0)),
            step("Sales", change(80.0)),
            step("Fees", change(15.0)),
            step("Subtotal", WaterfallKind::Subtotal),
            step("Rent", change(-45.0)),
            step("Other", WaterfallKind::Change(None)),
            step("Tax", change(-30.0)),
            step("End", WaterfallKind::End),
        ],
    )
    .y_title("Thousand")
}

fn pareto() -> StatSpec {
    let item = ParetoItem::new;
    StatSpec::pareto(
        "Complaints by cause",
        vec![
            item("Late", Some(48.0)),
            item("Damaged", Some(22.0)),
            item("Unknown", None),
            item("Wrong item", Some(65.0)),
            item("Price", Some(9.0)),
            item("Other", Some(6.0)),
        ],
    )
    .y_title("Complaints")
}

fn app_of(spec: StatSpec) -> App {
    App {
        chart: StatisticalState::new("chart", spec).unwrap(),
        events: Vec::new(),
        data: Loadable::Ready(()),
        dark: false,
        size: [760.0, 520.0],
    }
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..8 {
        rt.frame(1.0 / 60.0);
    }
}

fn run(app: App) -> Runtime<App> {
    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    rt.set_srgb_blend(true);
    rune_kit_extended::rune::render::cpu_boot::attach_text(&mut rt.text.atlas);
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

fn typed(rt: &mut Runtime<App>, text: &str) {
    press(rt, Key::Text(text.into()));
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn events(rt: &mut Runtime<App>) -> Vec<StatisticalEvent> {
    std::mem::take(&mut rt.state.events)
}

fn said(rt: &mut Runtime<App>) -> Vec<String> {
    rt.take_announcements()
        .into_iter()
        .map(|(t, _)| t)
        .collect()
}

fn nodes(node: &Value, role: &str, out: &mut Vec<Value>) {
    match node {
        Value::Object(map) => {
            if node["role"] == role {
                out.push(node.clone());
            }
            map.values().for_each(|v| nodes(v, role, out));
        }
        Value::Array(all) => all.iter().for_each(|v| nodes(v, role, out)),
        _ => {}
    }
}

fn of_role(rt: &Runtime<App>, role: &str) -> Vec<Value> {
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    nodes(&tree, role, &mut out);
    out
}

fn summary(rt: &Runtime<App>) -> String {
    let plot = of_role(rt, "application");
    assert_eq!(plot.len(), 1, "{plot:?}");
    plot[0]["description"].as_str().unwrap().to_owned()
}

/// The texts under elements whose path holds `part`.
fn texts(rt: &Runtime<App>, part: &str) -> Vec<String> {
    rt.elements()
        .into_iter()
        .filter(|e| e.path.contains(part))
        .filter_map(|e| {
            let details = rt.element_details(&e.path)?;
            details.displayed_text().map(str::to_owned)
        })
        .collect()
}

/// The middle of a place of the plot, given as shares of its width and height.
fn at(rt: &Runtime<App>, x: f32, y: f32) -> [f32; 2] {
    let [left, top, width, height] = rt.presented("chart/surface/area").unwrap().0;
    [left + x * width, top + y * height]
}

fn point(rt: &mut Runtime<App>, [x, y]: [f32; 2]) {
    rt.pointer_move(x, y);
    settle(rt);
}

fn click_at(rt: &mut Runtime<App>, [x, y]: [f32; 2]) {
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

#[test]
fn j1_a_histogram_states_its_rule_and_what_it_left_out() {
    let rt = run(app_of(histogram()));
    let said = summary(&rt);
    for part in [
        "400 values in",
        "Bins of width 10 with an edge at 0.",
        "Each bin includes its lower edge and not its upper; the last includes both.",
        "Left out: 1 missing, 1 not finite.",
        "Outside the edges: 0 below, 0 above.",
    ] {
        assert!(said.contains(part), "{part}: {said}");
    }
}

#[test]
fn j1_a_box_plot_names_its_method_outliers_and_empty_group() {
    let rt = run(app_of(boxes()));
    let said = summary(&rt);
    assert!(said.contains("linear interpolation"), "{said}");
    assert!(
        said.contains(
            "North: 9 values, median 5, quartiles 3 and 7, whiskers 1 to 8, 1 outliers, \
             0 missing, 0 not finite."
        ),
        "{said}"
    );
    assert!(
        said.contains("West: no values, 1 missing, 0 not finite."),
        "{said}"
    );
    assert!(texts(&rt, "chart%2Fvalue").contains(&"no value".to_owned()));
}

#[test]
fn j2_a_zero_a_missing_cell_and_the_scale() {
    let rt = run(app_of(heat(ColorScale::Diverging { middle: 0.0 })));
    // The first row is at the top, and so is its name.
    let ticks: Vec<String> = texts(&rt, "chart%2Fsurface%2Fy-tick");
    assert_eq!(ticks, ["North", "South", "West", "East"]);
    let values = texts(&rt, "chart%2Fvalue");
    assert!(values.contains(&"0".to_owned()), "{values:?}");
    // 18 cells with a finite value show it; the missing and the infinite one show no number.
    assert_eq!(values.len(), 18, "{values:?}");
    let legend = texts(&rt, "chart%2Flegend");
    for part in ["\u{2212}8", "8", "Cross: no value", "Slash: not finite"] {
        assert!(legend.contains(&part.to_owned()), "{part}: {legend:?}");
    }
    let said = summary(&rt);
    assert!(
        said.contains("1 cells without a value, 1 not finite."),
        "{said}"
    );
    assert!(
        said.contains("Color runs from \u{2212}8 through 0 to 8."),
        "{said}"
    );
}

#[test]
fn j2_counted_points_say_what_they_left_out() {
    let rt = run(app_of(counts()));
    let said = summary(&rt);
    assert!(said.contains("10 columns by 6 rows."), "{said}");
    assert!(
        said.contains("Points left out: 1 missing, 0 not finite"),
        "{said}"
    );
}

#[test]
fn j3_waterfall_totals_and_legend() {
    let rt = run(app_of(waterfall()));
    let said = summary(&rt);
    assert!(said.contains("Start 120, end 140."), "{said}");
    assert!(
        said.contains("Changes without a value: 1 missing, 0 not finite."),
        "{said}"
    );
    assert!(said.contains("Subtotal: 215."), "{said}");
    let legend = texts(&rt, "chart%2Flegend");
    assert!(legend.contains(&"Rise: hollow".to_owned()), "{legend:?}");
    assert!(legend.contains(&"Fall: striped".to_owned()), "{legend:?}");
    assert!(texts(&rt, "chart%2Fvalue").contains(&"+80".to_owned()));
}

#[test]
fn j3_pareto_bars_are_sorted_and_shares_reach_the_whole() {
    let mut rt = run(app_of(pareto()));
    let said = summary(&rt);
    assert!(
        said.contains("5 categories with a value, total 150."),
        "{said}"
    );
    assert!(
        said.contains("Wrong item: 65, cumulative share 43.3%."),
        "{said}"
    );
    assert!(said.contains("Other: 6, cumulative share 100%."), "{said}");
    assert!(
        said.contains("Not in the total: 1 missing, 0 not finite."),
        "{said}"
    );
    click(&mut rt, "chart/toolbar/table");
    let cells: Vec<String> = of_role(&rt, "cell")
        .iter()
        .map(|c| c["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(&cells[..4], ["Wrong item", "65", "65", "43.3%"]);
    assert_eq!(
        &cells[cells.len() - 4..],
        ["Unknown", "no value", "none", "none"]
    );
}

/// The labels beside the plot get a third of the width; a share without room there is left out
/// instead of cutting the start of its value.
#[test]
fn j3_shares_beside_the_axis_need_room() {
    let shares = |width: f32| {
        let mut app = app_of(pareto());
        app.size[0] = width;
        let mut rt = run(app);
        settle(&mut rt);
        let all = texts(&rt, "chart%2Fsurface");
        let value = all.iter().any(|t| t.starts_with("100"));
        assert!(value, "{all:?}");
        all.iter().filter(|t| t.ends_with("%)")).count()
    };
    assert!(shares(600.0) > 1);
    assert_eq!(shares(200.0), 0);
}

#[test]
fn j4_the_keys_of_a_chart() {
    let mut rt = run(app_of(pareto()));
    click(&mut rt, "chart/plot");
    // The click itself chose the item under the pointer.
    assert_eq!(events(&mut rt).len(), 1);
    said(&mut rt);
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.chart.current(), Some(StatItem::Category(3)));
    let spoken = said(&mut rt);
    assert_eq!(
        spoken.last().map(String::as_str),
        Some("Wrong item: Value: 65, Cumulative: 65, Cumulative share: 43.3%")
    );
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.chart.current(), Some(StatItem::Category(0)));
    press(&mut rt, Key::End);
    assert_eq!(rt.state.chart.current(), Some(StatItem::Category(2)));
    assert!(events(&mut rt).is_empty());
    press(&mut rt, Key::Enter);
    assert_eq!(
        events(&mut rt),
        [StatisticalEvent::Activated(StatItem::Category(2))]
    );
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.chart.current(), None);

    typed(&mut rt, "+");
    let zoomed = rt.state.chart.plot().viewport().x;
    assert_eq!(zoomed.end() - zoomed.start(), 3.0);
    assert_eq!(events(&mut rt), [StatisticalEvent::ViewportChanged(zoomed)]);
    press(&mut rt, Key::PageDown);
    // The range stays inside the data.
    assert_eq!(rt.state.chart.plot().viewport().x.end(), 6.0);
    events(&mut rt);
    // A step out of the range moves it and reports that once (`STA-062`).
    press(&mut rt, Key::Home);
    let moved = rt.state.chart.plot().viewport().x;
    assert_eq!(moved.start(), 0.0);
    assert_eq!(events(&mut rt), [StatisticalEvent::ViewportChanged(moved)]);
    press(&mut rt, Key::Right);
    assert!(events(&mut rt).is_empty(), "still inside the range");
    typed(&mut rt, "0");
    assert_eq!(rt.state.chart.plot().viewport().x.end(), 6.0);
    events(&mut rt);
    typed(&mut rt, "t");
    assert_eq!(events(&mut rt), [StatisticalEvent::TableToggled(true)]);
    assert_eq!(of_role(&rt, "table").len(), 1);
}

#[test]
fn j4_rows_of_a_heatmap_move_up_and_down() {
    let mut rt = run(app_of(heat(ColorScale::Sequential)));
    click(&mut rt, "chart/plot");
    let cell = |column, row| Some(StatItem::Cell { column, row });
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.chart.current(), cell(1, 1));
    press(&mut rt, Key::Up);
    assert_eq!(rt.state.chart.current(), cell(1, 0));
    // Bins run from the bottom: up is the next row.
    let mut rt = run(app_of(counts()));
    click(&mut rt, "chart/plot");
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Up);
    assert_eq!(rt.state.chart.current(), cell(0, 1));
}

#[test]
fn j4_pointer_readout_click_and_button() {
    let mut rt = run(app_of(heat(ColorScale::Sequential)));
    // The top left cell: Monday, the first row.
    let top_left = at(&rt, 0.1, 0.12);
    point(&mut rt, top_left);
    let tip = texts(&rt, "chart%2Ftooltip");
    assert_eq!(tip, ["Mon, North", "Value: \u{2212}6"]);
    assert!(events(&mut rt).is_empty());
    click_at(&mut rt, top_left);
    assert_eq!(
        events(&mut rt),
        [StatisticalEvent::Activated(StatItem::Cell {
            column: 0,
            row: 0
        })]
    );
    click(&mut rt, "chart/toolbar/table");
    assert_eq!(events(&mut rt), [StatisticalEvent::TableToggled(true)]);
}

#[test]
fn j4_invalid_data_are_refused_and_change_nothing() {
    let mut state = StatisticalState::new("chart", pareto()).unwrap();
    let bad = StatSpec::pareto("p", vec![ParetoItem::new("a", Some(-1.0))]);
    assert_eq!(state.set_spec(bad), Err(ModelError::InvalidDomain));
    assert_eq!(state.items(), 6);
    state.set_spec(waterfall()).unwrap();
    assert!(matches!(state.figures(), Figures::Waterfall(_)));
    // Nothing to show is no error.
    for spec in [
        StatSpec::histogram("h", Vec::new(), Binning::Count(4)),
        StatSpec::box_plot("b", Vec::new()),
        StatSpec::waterfall("w", Vec::new()),
        StatSpec::pareto("p", Vec::new()),
    ] {
        let mut rt = run(app_of(spec));
        assert!(summary(&rt).starts_with("No data."));
        click(&mut rt, "chart/plot");
        press(&mut rt, Key::Right);
        press(&mut rt, Key::Enter);
        typed(&mut rt, "+");
        assert!(
            events(&mut rt)
                .iter()
                .all(|e| !matches!(e, StatisticalEvent::Activated(_)))
        );
    }
}

#[test]
fn a_small_chart_keeps_its_plot() {
    let mut app = app_of(waterfall());
    app.size = [200.0, 130.0];
    let mut rt = run(app);
    // What no longer has room fades out.
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    assert!(texts(&rt, "chart%2Flegend").is_empty());
    assert!(rt.presented("chart/toolbar").is_none());
}

fn picture(rt: &mut Runtime<App>) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        SIZE,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    // Without these nothing that scrolls is clipped.
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (SIZE.0 * SIZE.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, SIZE.0, SIZE.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(folder: &Path, name: &str, pixels: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, pixels);
    std::fs::write(folder.join(name), png.unwrap()).unwrap();
}

#[test]
fn pictures_in_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/statistical-charts");
    let all = [
        ("histogram", histogram()),
        ("boxes", boxes()),
        ("heatmap", heat(ColorScale::Diverging { middle: 0.0 })),
        ("counts", counts()),
        ("waterfall", waterfall()),
        ("pareto", pareto()),
    ];
    for (name, spec) in all {
        for (dark, shade) in [(false, "light"), (true, "dark")] {
            let mut app = app_of(spec.clone());
            app.dark = dark;
            let mut rt = run(app);
            click(&mut rt, "chart/plot");
            press(&mut rt, Key::Home);
            press(&mut rt, Key::Right);
            for _ in 0..40 {
                rt.frame(1.0 / 60.0);
            }
            let pixels = picture(&mut rt);
            save(&folder, &format!("{name}-{shade}.png"), &pixels);
            typed(&mut rt, "t");
            for _ in 0..40 {
                rt.frame(1.0 / 60.0);
            }
            let pixels = picture(&mut rt);
            save(&folder, &format!("{name}-table-{shade}.png"), &pixels);
        }
    }
}

#[test]
fn sta012_bins_of_different_widths_are_said() {
    let spec = |edges: Vec<f64>| {
        let values = some(&[1.0, 2.0, 3.0, 12.0]);
        StatSpec::histogram("h", values, Binning::Edges(edges.into()))
    };
    let rt = run(app_of(spec(vec![0.0, 5.0, 25.0])));
    let said = summary(&rt);
    assert!(
        said.contains("Bins differ in width; heights are counts."),
        "{said}"
    );
    let Figures::Histogram(figures) = rt.state.chart.figures() else {
        panic!("no histogram");
    };
    assert_eq!(figures.counts, [3, 1], "counts, not densities");
    let rt = run(app_of(spec(vec![0.0, 10.0, 20.0])));
    assert!(!summary(&rt).contains("differ in width"));
}

#[test]
fn sta063_sta064_the_wheel_and_a_drag_move_the_range_along_x_only() {
    let mut rt = run(app_of(pareto()));
    let home = rt.state.chart.plot().viewport();
    let [x, y] = at(&rt, 0.5, 0.5);
    let wheel = |mods: Mods| WheelEvent::new(0.0, 100.0).at(x, y).mods(mods);
    // Without the focus and without a modifier the wheel belongs to the page.
    rt.wheel_event(wheel(Mods::default()));
    settle(&mut rt);
    assert_eq!(rt.state.chart.plot().viewport(), home);
    let ctrl = Mods {
        ctrl: true,
        ..Mods::default()
    };
    rt.wheel_event(wheel(ctrl));
    settle(&mut rt);
    let zoomed = rt.state.chart.plot().viewport();
    assert!(zoomed.x.end() - zoomed.x.start() < home.x.end() - home.x.start());
    assert_eq!(zoomed.y, home.y);
    // With the focus on the chart the wheel needs no modifier.
    click_at(&mut rt, [x, y]);
    rt.wheel_event(wheel(Mods::default()));
    settle(&mut rt);
    let closer = rt.state.chart.plot().viewport();
    assert!(closer.x.end() - closer.x.start() < zoomed.x.end() - zoomed.x.start());
    // A drag pans, and not past the data.
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_move(x + 2_000.0, y + 100.0);
    rt.pointer_up(x + 2_000.0, y + 100.0);
    settle(&mut rt);
    let dragged = rt.state.chart.plot().viewport();
    assert_eq!(dragged.x.start(), home.x.start());
    assert_eq!(dragged.y, home.y);
    let width = |v: f64| (v * 1e9).round();
    assert_eq!(
        width(dragged.x.end() - dragged.x.start()),
        width(closer.x.end() - closer.x.start())
    );
}

#[test]
fn sta073_texts_come_from_messages_and_values_from_the_host() {
    let view = |app: &App, _: &mut Cx<App>| -> El {
        let messages = Messages {
            stat_count: "Anzahl".into(),
            stat_empty: "Keine Daten.".into(),
            ..Messages::default()
        };
        let kit = Kit::neutral(app.dark).with_ext(messages);
        let chart = StatisticalChart::new(|a: &App| &a.chart, |a: &mut App| &mut a.chart)
            .format_value(|v| format!("<{v}>"));
        col().size(760.0, 520.0).child(chart.build(app, &kit))
    };
    let start = |spec| {
        let mut rt = Runtime::new(app_of(spec), view, (800.0, 600.0), Env::new(false, 1.0));
        rune_kit_extended::rune::render::cpu_boot::attach_text(&mut rt.text.atlas);
        settle(&mut rt);
        settle(&mut rt);
        rt
    };
    let mut rt = start(histogram());
    click(&mut rt, "chart/plot");
    press(&mut rt, Key::Home);
    let tip = texts(&rt, "chart%2Ftooltip");
    assert_eq!(tip, ["<0> to <10>", "Anzahl: 2"]);
    let rt = start(StatSpec::pareto("p", Vec::new()));
    let said = summary(&rt);
    assert!(said.contains("Keine Daten."), "{said}");
}

#[test]
fn sta080_the_numbers_are_computed_only_when_the_data_change() {
    let mut rt = run(app_of(histogram()));
    let counts = |rt: &Runtime<App>| match rt.state.chart.figures() {
        Figures::Histogram(figures) => figures.counts.as_ptr(),
        _ => panic!("no histogram"),
    };
    let before = counts(&rt);
    click(&mut rt, "chart/plot");
    for key in [Key::Home, Key::Right, Key::PageDown] {
        press(&mut rt, key);
    }
    for text in ["+", "-", "0", "t", "t"] {
        typed(&mut rt, text);
    }
    assert_eq!(counts(&rt), before);
    // New data: the old numbers are still there while the new ones are made.
    rt.state.chart.set_spec(histogram()).unwrap();
    assert_ne!(counts(&rt), before);
}

#[test]
fn sta_loading_empty_and_failed_show_their_preset_instead_of_the_plot() {
    for (data, words) in [
        (Loadable::Loading, "Loading"),
        (Loadable::Empty, "Nothing here yet"),
        (Loadable::Failed("no answer".to_owned()), "no answer"),
    ] {
        let mut app = app_of(histogram());
        app.data = data;
        let rt = run(app);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains(words), "{words}: {tree}");
        assert!(rt.presented("chart/plot").is_none(), "{words}");
    }
}

#[test]
fn sta065_the_chosen_item_is_framed_and_named() {
    let mut rt = run(app_of(pareto()));
    let (plain, drawn) = (summary(&rt), picture(&mut rt));
    rt.state.chart.set_chosen(Some(StatItem::Category(3)));
    settle(&mut rt);
    assert_eq!(rt.state.chart.chosen(), Some(&StatItem::Category(3)));
    assert!(
        summary(&rt).starts_with("Chosen: Wrong item. "),
        "{}",
        summary(&rt)
    );
    assert!(summary(&rt).ends_with(&plain));
    assert!(picture(&mut rt) != drawn, "the frame is drawn");

    click(&mut rt, "chart/plot");
    said(&mut rt);
    press(&mut rt, Key::Home);
    let spoken = said(&mut rt);
    assert!(
        spoken
            .last()
            .is_some_and(|s| s.starts_with("Wrong item, chosen: "))
    );

    // It stays with the item when the data are replaced, and says nothing where it is not.
    rt.state.chart.set_spec(waterfall()).unwrap();
    settle(&mut rt);
    assert!(!summary(&rt).contains("Chosen"));
    rt.state.chart.set_spec(pareto()).unwrap();
    rt.state.chart.set_chosen(None);
    settle(&mut rt);
    assert_eq!(summary(&rt), plain);
}

#[test]
fn sta066_all_items_in_view_carry_their_value_or_none_does() {
    for (spec, items) in [
        (pareto as fn() -> StatSpec, 4),
        (histogram, 0),
        (waterfall, 0),
    ] {
        let mut found = Vec::new();
        for width in [760.0, 420.0, 260.0, 150.0] {
            let mut app = app_of(spec());
            app.size[0] = width;
            let rt = run(app);
            let count = texts(&rt, "chart%2Fvalue%2F").len();
            found.push(count);
        }
        assert!(found[0] >= items.max(3), "{found:?}");
        assert_eq!(found[3], 0, "too narrow for all: {found:?}");
        assert!(
            found.iter().all(|n| *n == 0 || *n == found[0]),
            "all or none: {found:?}"
        );
    }
}

#[test]
fn sta081_a_bar_at_the_end_of_the_numbers_has_a_chart() {
    let steps = vec![WaterfallStep {
        title: "Start".into(),
        kind: WaterfallKind::Start(1.75e308),
    }];
    let state = StatisticalState::new("c", StatSpec::waterfall("Large", steps)).unwrap();
    assert!(state.plot().viewport().y.end() >= 1.75e308);
}
