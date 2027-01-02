//! One window for all kinds of charts of this package, and what the tests read from it.

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, BuilderTable, ChartSpec, FinancialSpec, Mark, Series, SharePart,
    SpecialData, SpecialSpec,
};
use rune_kit_extended::model::map::MapSpec;
use rune_kit_extended::model::plot::{PaintRole, PlotState, Primitive, Sample};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cursor, Cx, El, Env, Key, Mods, Runtime, ScrollSpec, col};
use rune_kit_extended::rune_kit::{Kit, root};
use rune_kit_extended::view::charts::{
    BuilderEvent, BuilderState, CalendarHeatmap, CalendarHeatmapEvent, CalendarHeatmapState,
    ChartBuilder, ChartEvent, ChartGroup, ChartState, ChartView, DonutChart, DonutEvent,
    DonutState, FinancialChart, FinancialState, IndexChart, IndexEvent, IndexState, NoteMode,
    SlopeChart, SlopeEvent, SlopeState, SpecialChart, SpecialEvent, SpecialMove, SpecialState,
    ValueMove,
};
use rune_kit_extended::view::map::{MapState, MapView, PlaceMove};
use rune_kit_extended::view::messages::{ChartMessages, SpecialMessages};
use rune_kit_extended::view::tokens::ChartTokens;
use serde_json::Value;

use crate::support::{focused, nodes, press, press_with, rect, settle};

/// The chart of a test, one of all kinds.
pub enum Shown {
    Core(Box<ChartState>),
    Group(Box<ChartGroup>),
    Donut(Box<DonutState>),
    Slope(Box<SlopeState>),
    Days(Box<CalendarHeatmapState>),
    Index(Box<IndexState>),
    Special(Box<SpecialState>),
    Prices(Box<FinancialState>),
    Builder(Box<BuilderState>),
    Map(Box<MapState>),
}

/// What a test sets before the window opens, the chart, and everything that it reported.
#[allow(clippy::struct_excessive_bools)]
pub struct Desk {
    pub shown: Shown,
    pub size: (f32, f32),
    pub dark: bool,
    pub touch: bool,
    /// Puts the chart into a page that is longer than the window and scrolls.
    pub page: bool,
    /// Gives the chart a function for moved values.
    pub moves: bool,
    /// Takes the German texts.
    pub german: bool,
    /// Takes other colors than those of the kit.
    pub tokens: Option<ChartTokens>,
    /// How often Escape came to what is around the chart.
    pub escaped: usize,
    /// How notes can be used.
    pub edit_notes: bool,
    pub core: Vec<(usize, ChartEvent)>,
    pub donut: Vec<DonutEvent>,
    pub slope: Vec<SlopeEvent>,
    pub days: Vec<CalendarHeatmapEvent>,
    pub index: Vec<IndexEvent>,
    pub special: Vec<SpecialEvent>,
    pub builder: Vec<BuilderEvent>,
    pub moved: Vec<ValueMove>,
    pub special_moved: Vec<SpecialMove>,
    pub place_moved: Vec<PlaceMove>,
}

macro_rules! parts {
    ($($get:ident $get_mut:ident $kind:ident $state:ty;)*) => {$(
        pub fn $get(s: &Desk) -> &$state {
            let Shown::$kind(state) = &s.shown else { panic!("another chart") };
            state
        }
        pub fn $get_mut(s: &mut Desk) -> &mut $state {
            let Shown::$kind(state) = &mut s.shown else { panic!("another chart") };
            state
        }
    )*};
}

parts! {
    chart chart_mut Core ChartState;
    group group_mut Group ChartGroup;
    donut donut_mut Donut DonutState;
    slope slope_mut Slope SlopeState;
    days days_mut Days CalendarHeatmapState;
    index index_mut Index IndexState;
    special special_mut Special SpecialState;
    prices prices_mut Prices FinancialState;
    builder builder_mut Builder BuilderState;
    map map_mut Map MapState;
}

impl Desk {
    pub fn new(shown: Shown) -> Desk {
        Desk {
            shown,
            size: (800.0, 500.0),
            dark: false,
            touch: false,
            page: false,
            moves: false,
            german: false,
            tokens: None,
            escaped: 0,
            edit_notes: false,
            core: Vec::new(),
            donut: Vec::new(),
            slope: Vec::new(),
            days: Vec::new(),
            index: Vec::new(),
            special: Vec::new(),
            builder: Vec::new(),
            moved: Vec::new(),
            special_moved: Vec::new(),
            place_moved: Vec::new(),
        }
    }

    pub fn spec(spec: ChartSpec) -> Desk {
        Desk::new(Shown::Core(Box::new(ChartState::new("c", spec).unwrap())))
    }

    pub fn parts(parts: &[(&str, &str, f64)]) -> Desk {
        Desk::new(Shown::Donut(Box::new(
            DonutState::new("c", "Costs", shares(parts)).unwrap(),
        )))
    }

    pub fn data(data: impl Into<SpecialData>) -> Desk {
        Desk::special_spec(SpecialSpec::new("Special", data))
    }

    pub fn special_spec(spec: SpecialSpec) -> Desk {
        Desk::new(Shown::Special(Box::new(SpecialState::new("c", spec))))
    }

    pub fn financial(spec: FinancialSpec) -> Desk {
        Desk::new(Shown::Prices(Box::new(
            FinancialState::new("c", spec).unwrap(),
        )))
    }

    pub fn table(table: BuilderTable) -> Desk {
        Desk::new(Shown::Builder(Box::new(
            BuilderState::new("c", "Built", table).unwrap(),
        )))
    }

    pub fn world(spec: MapSpec) -> Desk {
        Desk::new(Shown::Map(Box::new(MapState::new("c", spec).unwrap())))
    }

    pub fn sized(mut self, width: f32, height: f32) -> Desk {
        self.size = (width, height);
        self
    }

    pub fn touched(mut self) -> Desk {
        self.touch = true;
        self
    }

    pub fn on_page(mut self) -> Desk {
        self.page = true;
        self
    }

    pub fn moving(mut self) -> Desk {
        self.moves = true;
        self
    }

    pub fn editing(mut self) -> Desk {
        self.edit_notes = true;
        self
    }

    /// Opens the window and draws it.
    pub fn open(self) -> Runtime<Desk> {
        let size = self.size;
        let mut rt = Runtime::new(self, view, size, Env::new(false, 1.0));
        settle(&mut rt);
        rt
    }
}

fn core_view(s: &Desk, kit: &Kit) -> El {
    let mode = if s.edit_notes {
        NoteMode::Edit
    } else {
        NoteMode::Read
    };
    let mut view = ChartView::new(chart, chart_mut)
        .notes(mode)
        .on_event(|s: &mut Desk, e, _| s.core.push((0, e)));
    if s.moves {
        view = view.on_move(|s: &mut Desk, m, _| s.moved.push(m));
    }
    view.build(s, kit)
}

fn special_view(s: &Desk, kit: &Kit) -> El {
    let mut view =
        SpecialChart::new(special, special_mut).on_event(|s: &mut Desk, e, _| s.special.push(e));
    if s.moves {
        view = view.on_move(|s: &mut Desk, m, _| s.special_moved.push(m));
    }
    view.build(s, kit)
}

fn map_view(s: &Desk, kit: &Kit) -> El {
    let mut view = MapView::new(map, map_mut);
    if s.moves {
        view = view.on_move(|s: &mut Desk, m, _| s.place_moved.push(m));
    }
    view.build(s, kit)
}

fn group_view(s: &Desk, kit: &Kit, charts: usize) -> El {
    let height = s.size.1 / f32::from(u16::try_from(charts).unwrap());
    let charts = (0..charts).map(|at| {
        let view = ChartGroup::view(group, group_mut, at)
            .on_event(move |s: &mut Desk, e, _| s.core.push((at, e)));
        col().w(s.size.0).h(height).child(view.build(s, kit))
    });
    col().children(charts)
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let mut kit = Kit::neutral(s.dark).with_touch_controls(s.touch);
    if s.german {
        kit = kit
            .with_ext(ChartMessages::german())
            .with_ext(SpecialMessages::german());
    }
    if let Some(tokens) = &s.tokens {
        kit = kit.with_ext(tokens.clone());
    }
    let mut layer = Vec::new();
    let body = match &s.shown {
        Shown::Core(_) => core_view(s, &kit),
        Shown::Group(charts) => group_view(s, &kit, charts.len()),
        Shown::Donut(_) => DonutChart::new(donut, donut_mut)
            .on_event(|s: &mut Desk, e, _| s.donut.push(e))
            .build(s, &kit),
        Shown::Slope(_) => SlopeChart::new(slope, slope_mut)
            .on_event(|s: &mut Desk, e, _| s.slope.push(e))
            .build(s, &kit),
        Shown::Days(_) => CalendarHeatmap::new(days, days_mut)
            .on_event(|s: &mut Desk, e, _| s.days.push(e))
            .build(s, &kit),
        Shown::Index(_) => IndexChart::new(index, index_mut)
            .on_event(|s: &mut Desk, e, _| s.index.push(e))
            .build(s, &kit),
        Shown::Special(_) => special_view(s, &kit),
        Shown::Prices(_) => FinancialChart::new(prices, prices_mut).build(s, &kit),
        Shown::Builder(_) => ChartBuilder::new(builder, builder_mut)
            .map(|_, _| col().key("the-map"))
            .on_event(|s: &mut Desk, e, _| s.builder.push(e))
            .build(s, &kit, &mut layer),
        Shown::Map(_) => map_view(s, &kit),
    };
    let body = col()
        .key("frame")
        .w(s.size.0)
        .h(s.size.1)
        .on_escape(|s: &mut Desk, _| s.escaped += 1)
        .child(body);
    if s.page {
        let long = col().child(body).child(col().w(s.size.0).h(2000.0));
        return root(
            col()
                .key("page")
                .w(s.size.0)
                .h(s.size.1)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(long),
            layer,
        );
    }
    root(body, layer)
}

// --- Data ---

pub fn id(name: &str) -> Id {
    Id::new(name)
}

pub fn shares(parts: &[(&str, &str, f64)]) -> Vec<SharePart> {
    let part = |(key, title, value): &(&str, &str, f64)| SharePart::new(id(key), *title, *value);
    parts.iter().map(part).collect()
}

/// Samples at 0, 1, 2 and so on.
pub fn run(values: &[Option<f64>]) -> Vec<Sample> {
    let places = (0_u32..).map(f64::from);
    places
        .zip(values)
        .map(|(x, y)| Sample { x, y: *y })
        .collect()
}

pub fn all(values: &[f64]) -> Vec<Sample> {
    run(&values.iter().copied().map(Some).collect::<Vec<_>>())
}

pub fn pairs(values: &[(f64, f64)]) -> Vec<Sample> {
    values
        .iter()
        .map(|&(x, y)| Sample { x, y: Some(y) })
        .collect()
}

/// A series whose title is its key with a large first letter.
pub fn series(key: &str, mark: Mark, samples: Vec<Sample>) -> Series {
    Series::new(id(key), title_of(key), mark, samples)
}

pub fn title_of(key: &str) -> String {
    let (first, rest) = key.split_at(1);
    first.to_uppercase() + rest
}

pub fn categories(names: &[&str]) -> AxisKind {
    AxisKind::Categories(
        names
            .iter()
            .map(|n| (*n).to_owned())
            .collect::<Vec<_>>()
            .into(),
    )
}

pub fn named(names: &[&str]) -> ChartSpec {
    ChartSpec::new(
        "Chart",
        AxisSpec::new("", categories(names)),
        AxisSpec::new("", AxisKind::Linear),
    )
}

pub fn numbered() -> ChartSpec {
    ChartSpec::new(
        "Chart",
        AxisSpec::new("", AxisKind::Linear),
        AxisSpec::new("", AxisKind::Linear),
    )
}

// --- Results ---

/// The stable code of the error.
pub fn code<T>(result: Result<T, ModelError>) -> &'static str {
    result.map_or_else(|error| error.code(), |_| "no error")
}

/// The code of the error of `limit_exceeded` with the name of the limit.
pub fn limit<T>(result: Result<T, ModelError>) -> &'static str {
    match result {
        Err(ModelError::LimitExceeded { limit }) => limit,
        Err(error) => error.code(),
        Ok(_) => "no error",
    }
}

pub fn near(a: f64, b: f64, by: f64) {
    assert!((a - b).abs() <= by, "{a} is not within {by} of {b}");
}

// --- What a plot draws ---

/// The boxes of the bars of each series, in the order of the series, each from left to right and top
/// to bottom. A bar can have an edge and stripes, so boxes inside another one are left out.
pub fn bars(plot: &PlotState) -> Vec<Vec<[f32; 4]>> {
    let mut by_series: std::collections::BTreeMap<u8, Vec<[f32; 4]>> =
        std::collections::BTreeMap::new();
    for shape in plot.scene().primitives() {
        if let Primitive::Rect {
            rect,
            role: PaintRole::Series(at) | PaintRole::Area(at),
        } = shape
        {
            by_series.entry(*at).or_default().push(*rect);
        }
    }
    let outer = |rects: Vec<[f32; 4]>| {
        let mut kept: Vec<[f32; 4]> = Vec::new();
        for (at, one) in rects.iter().enumerate() {
            let covered = rects.iter().enumerate().any(|(other_at, other)| {
                other_at != at && inside(*one, *other) && (!inside(*other, *one) || other_at < at)
            });
            if !covered {
                kept.push(*one);
            }
        }
        kept.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        kept
    };
    by_series.into_values().map(outer).collect()
}

fn inside([x, y, w, h]: [f32; 4], [left, top, width, height]: [f32; 4]) -> bool {
    const AIR: f32 = 1.6;
    x >= left - AIR && y >= top - AIR && x + w <= left + width + AIR && y + h <= top + height + AIR
}

/// Where the value stands on an axis whose ticks are these.
fn along(ticks: &[(f32, f64)], value: f64) -> f64 {
    let (first, last) = (ticks[0], ticks[ticks.len() - 1]);
    let share = (value - first.1) / (last.1 - first.1);
    f64::from(first.0) + share * f64::from(last.0 - first.0)
}

pub fn x_at(plot: &PlotState, value: f64) -> f64 {
    along(plot.scene().x_ticks(), value)
}

pub fn y_at(plot: &PlotState, value: f64) -> f64 {
    along(plot.scene().y_ticks(), value)
}

pub fn lines(plot: &PlotState) -> Vec<(PaintRole, Vec<[f32; 2]>)> {
    let line = |shape: &Primitive| match shape {
        Primitive::Polyline { points, role, .. } => Some((*role, points.clone())),
        _ => None,
    };
    plot.scene().primitives().iter().filter_map(line).collect()
}

/// The place of the plot itself in the window: the element that is as large as the picture of the
/// plot, in the element with this key.
pub fn plot_origin(rt: &Runtime<Desk>, key: &str, plot: &PlotState) -> (f32, f32) {
    let (width, height) = plot.scene().size();
    let [left, top, wide, high] = rect(rt, &format!("{key}/plot"));
    let fits = |r: &[f32; 4]| {
        (r[2] - width).abs() < 1.0
            && (r[3] - height).abs() < 1.0
            && r[0] >= left - 1.0
            && r[1] >= top - 1.0
            && r[0] + r[2] <= left + wide + 1.0
            && r[1] + r[3] <= top + high + 1.0
    };
    let found = rt.elements().into_iter().map(|e| e.rect).find(fits);
    let found = found.unwrap_or_else(|| panic!("nothing in {key}/plot is {width} by {height}"));
    (found[0], found[1])
}

/// A place of the plot of the chart `c`, in the window.
pub fn in_window(rt: &Runtime<Desk>, [x, y]: [f32; 2]) -> (f32, f32) {
    let (left, top) = plot_origin(rt, "c", chart(&rt.state).plot());
    (left + x, top + y)
}

pub fn middle([x, y, w, h]: [f32; 4]) -> [f32; 2] {
    [x + w / 2.0, y + h / 2.0]
}

#[allow(clippy::cast_possible_truncation)]
pub fn small(value: f64) -> f32 {
    value as f32
}

// --- What a user reads, hears and does ---

/// All texts that stand in the window.
pub fn texts(rt: &Runtime<Desk>) -> Vec<String> {
    rt.elements()
        .into_iter()
        .filter_map(|e| e.text)
        .filter(|t| !t.is_empty())
        .collect()
}

/// All texts that stand in the window or that a screen reader finds there, one on each line.
pub fn everything(rt: &mut Runtime<Desk>) -> String {
    let mut all = texts(rt);
    all.extend(nodes(rt).iter().map(strings));
    all.join("\n")
}

/// Every text of a node of the accessibility tree.
pub fn strings(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(all) => all.iter().map(strings).collect::<Vec<_>>().join("\n"),
        Value::Object(map) => map.values().map(strings).collect::<Vec<_>>().join("\n"),
        _ => String::new(),
    }
}

/// Everything that a screen reader finds at the elements with this name: role, name, description.
pub fn described(rt: &mut Runtime<Desk>, name: &str) -> String {
    let all = nodes(rt);
    let found: Vec<_> = all
        .iter()
        .filter(|n| n["name"] == name)
        .map(strings)
        .collect();
    assert!(!found.is_empty(), "no element is named {name}");
    found.join("\n")
}

/// The texts in the element with this key.
pub fn texts_in(rt: &Runtime<Desk>, key: &str) -> String {
    let all = rt.elements();
    let Some(outer) = all.iter().find(|e| e.key.as_deref() == Some(key)) else {
        panic!("{key} is not there")
    };
    let within = all.iter().filter(|e| e.path.starts_with(&outer.path));
    within
        .filter_map(|e| e.text.clone())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn tooltip(rt: &Runtime<Desk>) -> String {
    texts_in(rt, "c/tooltip")
}

/// What was announced since the last call.
pub fn heard(rt: &mut Runtime<Desk>) -> String {
    rt.take_announcements()
        .into_iter()
        .map(|(text, _)| text)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Presses a key and gives what is announced then.
pub fn press_and_hear(rt: &mut Runtime<Desk>, key: Key) -> String {
    heard(rt);
    press(rt, key);
    heard(rt)
}

/// Goes on with Tab until End makes an item of the chart the current one, then to the first item.
pub fn reach(rt: &mut Runtime<Desk>, has_current: impl Fn(&Desk) -> bool) {
    for _ in 0..20 {
        press(rt, Key::Tab);
        press(rt, Key::End);
        if has_current(&rt.state) {
            press(rt, Key::Home);
            return;
        }
    }
    panic!(
        "Tab does not reach the chart, the focus is at {}",
        focused(rt)
    );
}

pub fn key(sign: &str) -> Key {
    Key::Text(sign.to_owned())
}

pub fn alt() -> Mods {
    Mods {
        alt: true,
        ..Mods::default()
    }
}

pub fn alt_press(rt: &mut Runtime<Desk>, key: Key) {
    press_with(rt, key, alt());
}

/// Presses the button with this name.
pub fn push_button(rt: &mut Runtime<Desk>, name: &str) {
    rt.click_by_role("button", name);
    settle(rt);
}

pub fn hover(rt: &mut Runtime<Desk>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    settle(rt);
}

pub fn click_at(rt: &mut Runtime<Desk>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    settle(rt);
}

/// Takes something with the mouse and holds it at another place.
pub fn pull(rt: &mut Runtime<Desk>, from: (f32, f32), to: (f32, f32)) {
    hover(rt, from);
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
    settle(rt);
}

pub fn let_go(rt: &mut Runtime<Desk>, (x, y): (f32, f32)) {
    rt.pointer_up(x, y);
    settle(rt);
}

pub fn drag(rt: &mut Runtime<Desk>, from: (f32, f32), to: (f32, f32)) {
    pull(rt, from, to);
    let_go(rt, to);
}

/// The first place, from the top left of the chart, where the mouse would take something.
pub fn open_hand(rt: &mut Runtime<Desk>) -> Option<(f32, f32)> {
    let (width, height) = rt.state.size;
    let mut y = 4.0;
    while y < height {
        let mut x = 4.0;
        while x < width {
            rt.pointer_move(x, y);
            rt.frame(1.0 / 60.0);
            if rt.cursor() == Cursor::Grab {
                return Some((x, y));
            }
            x += 7.0;
        }
        y += 7.0;
    }
    None
}

/// The middle of the element with this text.
pub fn place_of(rt: &Runtime<Desk>, text: &str) -> (f32, f32) {
    let all = rt.elements();
    let found = all.iter().find(|e| e.text.as_deref() == Some(text));
    let found =
        found.unwrap_or_else(|| panic!("{text} does not stand in the window: {:?}", texts(rt)));
    let [x, y] = middle(found.rect);
    (x, y)
}

/// Every element lies in the frame of the chart.
pub fn nothing_leaves(rt: &Runtime<Desk>) {
    let [left, top, width, height] = rect(rt, "frame");
    for e in rt
        .elements()
        .iter()
        .filter(|e| e.text.is_some() || e.focusable)
    {
        let [x, y, w, h] = e.rect;
        let inside = x >= left - 0.5
            && y >= top - 0.5
            && x + w <= left + width + 0.5
            && y + h <= top + height + 0.5;
        assert!(
            inside || e.opacity == 0.0,
            "{:?} {:?} at {:?} leaves the chart",
            e.key,
            e.text,
            e.rect
        );
    }
}

/// No text lies on another one.
pub fn no_text_on_text(rt: &Runtime<Desk>) {
    let all: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| e.text.as_deref().is_some_and(|t| !t.trim().is_empty()))
        .collect();
    for (at, a) in all.iter().enumerate() {
        for b in &all[at + 1..] {
            let nested = a.path.starts_with(&b.path) || b.path.starts_with(&a.path);
            let across =
                (a.rect[0] + a.rect[2]).min(b.rect[0] + b.rect[2]) - a.rect[0].max(b.rect[0]);
            let down =
                (a.rect[1] + a.rect[3]).min(b.rect[1] + b.rect[3]) - a.rect[1].max(b.rect[1]);
            assert!(
                nested || across <= 1.0 || down <= 1.0,
                "{:?} and {:?} cover each other",
                a.text,
                b.text
            );
        }
    }
}

/// The areas that are filled, each as its upper and its lower edge.
pub type Edges = (Vec<[f32; 2]>, Vec<[f32; 2]>);

pub fn fills(plot: &PlotState) -> Vec<(PaintRole, Edges)> {
    let fill = |shape: &Primitive| match shape {
        Primitive::Area { points, base, role } => {
            let low = points.iter().map(|p| [p[0], *base]).collect();
            Some((*role, (points.clone(), low)))
        }
        Primitive::Ribbon { upper, lower, role } => Some((*role, (upper.clone(), lower.clone()))),
        _ => None,
    };
    plot.scene().primitives().iter().filter_map(fill).collect()
}

/// Where a drawn line stands at this place along x, if it reaches it.
pub fn height_at(line: &[[f32; 2]], x: f64) -> Option<f64> {
    let point = |p: [f32; 2]| (f64::from(p[0]), f64::from(p[1]));
    line.windows(2).find_map(|two| {
        let ((x0, y0), (x1, y1)) = (point(two[0]), point(two[1]));
        let between = x >= x0.min(x1) - 0.01 && x <= x0.max(x1) + 0.01;
        (between && x0 != x1).then(|| y0 + (y1 - y0) * (x - x0) / (x1 - x0))
    })
}

/// The heights between which each filled area lies at this place along x, from the top down.
pub fn filled_at(plot: &PlotState, x: f64) -> Vec<[f64; 2]> {
    let between = |(_, (upper, lower)): (PaintRole, Edges)| {
        let (a, b) = (height_at(&upper, x)?, height_at(&lower, x)?);
        Some([a.min(b), a.max(b)])
    };
    let mut all: Vec<_> = fills(plot).into_iter().filter_map(between).collect();
    all.sort_by(|a, b| a[0].total_cmp(&b[0]));
    all
}

/// The signs of points in the order from left to right: role, middle and size.
pub fn signs(plot: &PlotState) -> Vec<(PaintRole, [f32; 2], f32)> {
    let sign = |shape: &Primitive| match shape {
        Primitive::Marker { at, size, role, .. } => Some((*role, *at, *size)),
        _ => None,
    };
    let mut all: Vec<_> = plot.scene().primitives().iter().filter_map(sign).collect();
    all.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
    all
}

/// The plot of the chart `c`.
pub fn plot(rt: &Runtime<Desk>) -> &PlotState {
    chart(&rt.state).plot()
}

/// The series and the position of the value that Enter reports.
pub fn activated(rt: &mut Runtime<Desk>) -> (String, usize) {
    rt.state.core.clear();
    press(rt, Key::Enter);
    let found = rt.state.core.iter().find_map(|(_, e)| match e {
        ChartEvent::Activated { series, index, .. } => Some((series.to_string(), *index)),
        _ => None,
    });
    found.expect("Enter reports the current value")
}

pub fn has_current(s: &Desk) -> bool {
    chart(s).plot().current().is_some()
}

/// The longest part of a text of the library that is not filled in.
pub fn fixed(template: &str) -> String {
    let parts = template
        .split('{')
        .map(|part| part.split_once('}').map_or(part, |(_, after)| after));
    let longest = parts.max_by_key(|part| part.trim().len()).unwrap_or("");
    assert!(longest.trim().len() > 1, "{template} has no fixed part");
    longest.trim().to_owned()
}

/// What the window shows, one pixel for a point.
pub struct Pixels {
    width: usize,
    colors: Vec<[u8; 4]>,
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn pixels(rt: &mut Runtime<Desk>) -> Pixels {
    let (width, height) = (rt.state.size.0 as u32, rt.state.size.1 as u32);
    let mut painter = CpuPainter::new(1);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        (width, height),
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut bytes = vec![0_u8; (width * height * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut bytes, width, height));
    let colors = bytes.as_chunks::<4>().0.to_vec();
    Pixels {
        width: width as usize,
        colors,
    }
}

impl Pixels {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn at(&self, (x, y): (f32, f32)) -> [u8; 4] {
        self.colors[y as usize * self.width + x as usize]
    }

    /// The most colorful pixel in a small square around a place.
    pub fn most_colorful(&self, (x, y): (f32, f32), around: i8) -> [u8; 4] {
        let steps = -around..=around;
        let all = steps.clone().flat_map(|dx| {
            steps
                .clone()
                .map(move |dy| (x + f32::from(dx), y + f32::from(dy)))
        });
        all.map(|at| self.at(at))
            .max_by_key(|c| colorful(*c))
            .unwrap()
    }

    /// How many pixels are more colorful than a gray can be.
    pub fn with_color(&self) -> usize {
        self.colors.iter().filter(|c| colorful(**c) > 70).count()
    }

    pub fn count(&self, color: [u8; 3]) -> usize {
        // The painter writes blue first.
        self.colors
            .iter()
            .filter(|c| [c[2], c[1], c[0]] == color)
            .count()
    }
}

/// The difference between the strongest and the weakest of red, green and blue.
pub fn colorful([a, b, c, _]: [u8; 4]) -> u8 {
    a.max(b).max(c) - a.min(b).min(c)
}

/// How far two colors are apart, over red, green and blue.
pub fn apart(a: [u8; 4], b: [u8; 4]) -> u32 {
    a.iter()
        .zip(b)
        .take(3)
        .map(|(a, b)| u32::from(a.abs_diff(b)))
        .sum()
}

/// Checks that the chart has one tab stop beside its buttons.
pub fn one_tab_stop(rt: &Runtime<Desk>) {
    let stops: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable && e.role != "button")
        .map(|e| (e.key, e.role))
        .collect();
    assert_eq!(stops.len(), 1, "{stops:?}");
}
